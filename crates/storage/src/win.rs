//! The few things that need Windows itself: who the current user is, whether
//! Wain Hub runs as admin, and the Recycle Bin shell calls.
//!
//! Compiled on Windows, and type-checked elsewhere with `--features win-typecheck`.
//! On other systems the functions return "nothing" so the rest still works.

use crate::error::StorageError;
use std::path::PathBuf;

#[cfg(any(windows, feature = "win-typecheck"))]
#[cfg_attr(not(windows), allow(dead_code))]
mod imp {
    use crate::error::StorageError;
    use std::ffi::c_void;
    use std::path::PathBuf;
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TokenUser, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_USER,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject, INFINITE,
    };
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows_sys::Win32::UI::Shell::{
        SHChangeNotify, SHEmptyRecycleBinW, SHQueryRecycleBinW, SHCNE_UPDATEDIR, SHCNF_PATHW,
        SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
    };

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    struct Token(HANDLE);
    impl Drop for Token {
        fn drop(&mut self) {
            // SAFETY: the handle came from OpenProcessToken and is closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn process_token() -> Option<Token> {
        let mut handle: HANDLE = std::ptr::null_mut();
        // SAFETY: valid out-pointer; GetCurrentProcess returns a pseudo handle.
        let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) };
        (ok != 0).then_some(Token(handle))
    }

    pub fn current_user_sid() -> Option<String> {
        let token = process_token()?;
        let mut needed = 0u32;
        // SAFETY: first call only asks for the buffer size.
        unsafe { GetTokenInformation(token.0, TokenUser, std::ptr::null_mut(), 0, &mut needed) };
        if needed == 0 {
            return None;
        }
        let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
        // SAFETY: buffer is at least `needed` bytes and 8-byte aligned.
        let ok = unsafe {
            GetTokenInformation(
                token.0,
                TokenUser,
                buffer.as_mut_ptr() as *mut c_void,
                needed,
                &mut needed,
            )
        };
        if ok == 0 {
            return None;
        }
        // SAFETY: on success the buffer starts with a TOKEN_USER.
        let user = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
        let mut text: windows_sys::core::PWSTR = std::ptr::null_mut();
        // SAFETY: the SID pointer is valid while `buffer` lives.
        if unsafe { ConvertSidToStringSidW(user.User.Sid, &mut text) } == 0 || text.is_null() {
            return None;
        }
        let mut len = 0usize;
        // SAFETY: Windows returns a NUL-terminated string.
        while unsafe { *text.add(len) } != 0 {
            len += 1;
        }
        // SAFETY: `len` units were just read above.
        let sid = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) });
        // SAFETY: the string was allocated by ConvertSidToStringSidW.
        unsafe { LocalFree(text as *mut c_void) };
        Some(sid)
    }

    pub fn is_elevated() -> bool {
        let Some(token) = process_token() else {
            return false;
        };
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        // SAFETY: `elevation` is the right type and size for TokenElevation.
        let ok = unsafe {
            GetTokenInformation(
                token.0,
                TokenElevation,
                &mut elevation as *mut TOKEN_ELEVATION as *mut c_void,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut size,
            )
        };
        ok != 0 && elevation.TokenIsElevated != 0
    }

    pub fn user_recycle_bin_folders() -> Vec<(String, PathBuf)> {
        let Some(sid) = current_user_sid() else {
            return Vec::new();
        };
        (b'A'..=b'Z')
            .filter_map(|letter| {
                let drive = format!("{}:", letter as char);
                let folder = PathBuf::from(format!("{drive}\\$Recycle.Bin\\{sid}"));
                folder.is_dir().then_some((drive, folder))
            })
            .collect()
    }

    /// Windows' own totals for one drive's Recycle Bin (fast, no file walking).
    pub fn query_recycle_bin(drive: &str) -> Option<(u64, u64)> {
        let root = wide(&format!("{drive}\\"));
        // SAFETY: zeroed POD struct with cbSize set, as the API requires.
        let mut info: SHQUERYRBINFO = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
        // SAFETY: valid NUL-terminated root and struct pointer.
        let result = unsafe { SHQueryRecycleBinW(root.as_ptr(), &mut info) };
        if result < 0 {
            return None;
        }
        let bytes = info.i64Size;
        let items = info.i64NumItems;
        Some((bytes.max(0) as u64, items.max(0) as u64))
    }

    pub fn empty_recycle_bin() -> Result<(), StorageError> {
        let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
        // SAFETY: null window and null root mean "all drives, no UI".
        let result = unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), flags) };
        // S_OK, or E_UNEXPECTED (0x8000FFFF) when it's already empty.
        if result >= 0 || result as u32 == 0x8000_FFFF {
            Ok(())
        } else {
            Err(StorageError::Refused(format!(
                "Windows couldn't empty the Recycle Bin (code {:#x}).",
                result as u32
            )))
        }
    }

    /// Starts `exe args` as admin (Windows shows its usual permission prompt)
    /// and waits for it to finish. Used only for clean-ups that need admin.
    pub fn run_elevated_and_wait(exe: &str, args: &str) -> Result<u32, StorageError> {
        let verb = wide("runas");
        let file = wide(exe);
        let params = wide(args);
        // SAFETY: zeroed POD struct; every pointer set below outlives the call.
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        // SAFETY: `info` is fully set up as the API requires.
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            let error = std::io::Error::last_os_error();
            return Err(StorageError::Refused(if error.raw_os_error() == Some(1223) {
                "Admin permission wasn't given, so nothing was changed.".to_string()
            } else {
                format!("Couldn't start the admin helper: {error}")
            }));
        }
        let mut code = 1u32;
        // SAFETY: hProcess is valid because SEE_MASK_NOCLOSEPROCESS was set.
        unsafe {
            WaitForSingleObject(info.hProcess, INFINITE);
            GetExitCodeProcess(info.hProcess, &mut code);
            CloseHandle(info.hProcess);
        }
        Ok(code)
    }

    /// Tells Explorer a folder changed, so open windows and the Recycle Bin
    /// icon refresh after we restore or delete items.
    pub fn notify_folder_changed(path: &str) {
        let wide_path = wide(path);
        // SAFETY: valid NUL-terminated path for SHCNF_PATHW.
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEDIR as i32,
                SHCNF_PATHW,
                wide_path.as_ptr() as *const c_void,
                std::ptr::null(),
            )
        };
    }
}

#[cfg(windows)]
pub use imp::*;

#[cfg(not(windows))]
mod fallback {
    use super::*;

    pub fn current_user_sid() -> Option<String> {
        None
    }
    pub fn is_elevated() -> bool {
        false
    }
    pub fn user_recycle_bin_folders() -> Vec<(String, PathBuf)> {
        Vec::new()
    }
    pub fn query_recycle_bin(_drive: &str) -> Option<(u64, u64)> {
        None
    }
    pub fn empty_recycle_bin() -> Result<(), StorageError> {
        Err(StorageError::Unsupported("Emptying the Recycle Bin"))
    }
    pub fn notify_folder_changed(_path: &str) {}
    pub fn run_elevated_and_wait(_exe: &str, _args: &str) -> Result<u32, StorageError> {
        Err(StorageError::Unsupported("Running as admin"))
    }
}

#[cfg(not(windows))]
pub use fallback::*;
