//! Windows Core Audio. Runs only on Windows (checked by the GitHub Windows build).

use super::{Device, Session};
use crate::error::{HubError, Result};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, EDataFlow, IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};

fn err(what: &str, e: windows::core::Error) -> HubError {
    HubError::msg(format!("{what}: {}", e.message()))
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    // SAFETY: COM init is per thread and safe to repeat; the error for "already
    // initialised differently" is fine to ignore.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| err("Couldn't open Windows sound", e))
    }
}

/// Takes ownership of a COM-allocated string.
unsafe fn take(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as _));
    s
}

unsafe fn device_id(d: &IMMDevice) -> String {
    d.GetId().map(|p| take(p)).unwrap_or_default()
}

unsafe fn device_name(d: &IMMDevice) -> String {
    let Ok(store) = d.OpenPropertyStore(STGM_READ) else { return String::new() };
    let Ok(value) = store.GetValue(&PKEY_Device_FriendlyName) else { return String::new() };
    PropVariantToStringAlloc(&value).map(|p| take(p)).unwrap_or_default()
}

fn find(e: &IMMDeviceEnumerator, id: &str) -> Result<IMMDevice> {
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    // SAFETY: `wide` is NUL-terminated and outlives the call.
    unsafe { e.GetDevice(PCWSTR(wide.as_ptr())) }.map_err(|e| err("That sound device isn't there any more", e))
}

pub fn devices() -> Result<Vec<Device>> {
    let e = enumerator()?;
    let mut out = Vec::new();
    for (flow, kind) in [(eRender, "output"), (eCapture, "input")] {
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            let default = e.GetDefaultAudioEndpoint(flow, eConsole).map(|d| device_id(&d)).unwrap_or_default();
            let list = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE).map_err(|x| err("Couldn't list sound devices", x))?;
            for i in 0..list.GetCount().unwrap_or(0) {
                let Ok(d) = list.Item(i) else { continue };
                let id = device_id(&d);
                let (volume, muted) = match d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    Ok(v) => (v.GetMasterVolumeLevelScalar().unwrap_or(0.0), v.GetMute().map(|m| m.as_bool()).unwrap_or(false)),
                    Err(_) => (0.0, false),
                };
                out.push(Device { is_default: id == default, id, name: device_name(&d), kind: kind.into(), volume, muted });
            }
        }
    }
    let _: EDataFlow = eRender;
    Ok(out)
}

fn endpoint_volume(id: &str) -> Result<IAudioEndpointVolume> {
    let d = find(&enumerator()?, id)?;
    // SAFETY: live device interface.
    unsafe { d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }.map_err(|e| err("Couldn't change the volume", e))
}

pub fn set_device_volume(id: &str, volume: f32) -> Result<()> {
    // SAFETY: live interface; null event context is allowed.
    unsafe { endpoint_volume(id)?.SetMasterVolumeLevelScalar(volume.clamp(0.0, 1.0), std::ptr::null()) }.map_err(|e| err("Couldn't change the volume", e))
}

pub fn set_device_mute(id: &str, muted: bool) -> Result<()> {
    // SAFETY: as above.
    unsafe { endpoint_volume(id)?.SetMute(muted, std::ptr::null()) }.map_err(|e| err("Couldn't mute", e))
}

/// Calls `f` for every app session on the default output.
fn each_session(mut f: impl FnMut(u32, &IAudioSessionControl2)) -> Result<()> {
    let e = enumerator()?;
    // SAFETY: plain COM calls on live interfaces.
    unsafe {
        let d = e.GetDefaultAudioEndpoint(eRender, eConsole).map_err(|x| err("No sound output found", x))?;
        let manager = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).map_err(|x| err("Couldn't read app volumes", x))?;
        let list = manager.GetSessionEnumerator().map_err(|x| err("Couldn't read app volumes", x))?;
        for i in 0..list.GetCount().unwrap_or(0) {
            let Ok(control) = list.GetSession(i) else { continue };
            let Ok(c2) = control.cast::<IAudioSessionControl2>() else { continue };
            // S_OK (0) means "this is Windows' own system sounds": skip it.
            if c2.IsSystemSoundsSession().0 == 0 {
                continue;
            }
            let pid = c2.GetProcessId().unwrap_or(0);
            if pid != 0 {
                f(pid, &c2);
            }
        }
    }
    Ok(())
}

pub fn sessions() -> Result<Vec<Session>> {
    let mut out: Vec<Session> = Vec::new();
    each_session(|pid, c| {
        // SAFETY: interfaces from a live session.
        unsafe {
            let (volume, muted) = c.cast::<ISimpleAudioVolume>().map(|v| (v.GetMasterVolume().unwrap_or(1.0), v.GetMute().map(|m| m.as_bool()).unwrap_or(false))).unwrap_or((1.0, false));
            let peak = c.cast::<IAudioMeterInformation>().and_then(|m| m.GetPeakValue()).unwrap_or(0.0);
            match out.iter_mut().find(|s| s.pid == pid) {
                Some(s) => s.peak = s.peak.max(peak),
                None => out.push(Session { pid, volume, muted, peak }),
            }
        }
    })?;
    Ok(out)
}

pub fn set_app_volume(pid: u32, volume: f32) -> Result<()> {
    each_session(|p, c| {
        if p == pid {
            // SAFETY: live session interface.
            unsafe {
                if let Ok(v) = c.cast::<ISimpleAudioVolume>() {
                    let _ = v.SetMasterVolume(volume.clamp(0.0, 1.0), std::ptr::null());
                }
            }
        }
    })
}

pub fn set_app_mute(pid: u32, muted: bool) -> Result<()> {
    each_session(|p, c| {
        if p == pid {
            // SAFETY: live session interface.
            unsafe {
                if let Ok(v) = c.cast::<ISimpleAudioVolume>() {
                    let _ = v.SetMute(muted, std::ptr::null());
                }
            }
        }
    })
}
