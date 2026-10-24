use windows::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Whether a process id still names a running process.
#[must_use]
pub fn alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return false;
    };
    let mut code = 0u32;
    let ok = unsafe { GetExitCodeProcess(process, &mut code) }.is_ok();
    let _ = unsafe { CloseHandle(process) };
    ok && code == STILL_ACTIVE.0 as u32
}

#[cfg(test)]
#[path = "processes_test.rs"]
mod tests;
