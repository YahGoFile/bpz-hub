//! Runs Windows' own tools without flashing a console window.

use crate::error::{HubError, Result};
use std::process::{Command, Output};

/// A command that won't pop up a black window on Windows.
pub fn hidden(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// Runs a tool and returns what it printed. Non-zero exit is an error with its message.
pub fn run(program: &str, args: &[&str]) -> Result<String> {
    let output: Output = hidden(program)
        .args(args)
        .output()
        .map_err(|e| HubError::msg(format!("Couldn't run {program}: {e}")))?;
    let text = decode(&output.stdout);
    if output.status.success() {
        Ok(text)
    } else {
        let err = decode(&output.stderr);
        let detail = if err.trim().is_empty() { text } else { err };
        Err(HubError::msg(format!("{program} failed: {}", detail.trim())))
    }
}

/// Like `run`, but a failed exit still returns the output (tracert, netsh).
pub fn run_lenient(program: &str, args: &[&str]) -> Result<String> {
    let output = hidden(program)
        .args(args)
        .output()
        .map_err(|e| HubError::msg(format!("Couldn't run {program}: {e}")))?;
    Ok(decode(&output.stdout))
}

/// Console tools print in the OEM code page; anything non-UTF-8 is replaced, not fatal.
fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}
