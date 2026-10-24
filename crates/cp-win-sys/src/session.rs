//! Workstation lock: know when Win+L (or the screen lock) takes the session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, OpenInputDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostMessageW,
    PostQuitMessage, RegisterClassW, TranslateMessage, CW_USEDEFAULT, HWND_MESSAGE, MSG,
    WINDOW_EX_STYLE, WM_DESTROY, WM_QUIT, WM_WTSSESSION_CHANGE, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{w, PCWSTR};

/// `WTS_SESSION_LOCK` — the workstation was locked.
const SESSION_LOCK: usize = 0x7;

type Heard = Arc<dyn Fn() + Send + Sync + 'static>;

static LIVE: AtomicBool = AtomicBool::new(false);
static HELD: Mutex<Option<Heard>> = Mutex::new(None);
static CLASS: OnceLock<()> = OnceLock::new();

/// True when the interactive desktop is not ours (typical of a locked workstation).
#[must_use]
pub fn locked() -> bool {
    match unsafe { OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) } {
        Ok(desk) => {
            let _ = unsafe { CloseDesktop(desk) };
            false
        }
        Err(_) => true,
    }
}

/// Keep listening until dropped. Fires `heard` on the listener thread when the
/// session locks; callers should hop to their UI thread.
pub struct Listening {
    stop: Arc<AtomicBool>,
    /// HWND as isize so Drop can PostQuit across threads (HWND is !Send).
    hwnd: Arc<Mutex<Option<isize>>>,
    join: Option<JoinHandle<()>>,
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Ok(slot) = self.hwnd.lock() {
            if let Some(raw) = *slot {
                let hwnd = HWND(raw as *mut _);
                let _ = unsafe { PostMessageW(Some(hwnd), WM_QUIT, WPARAM(0), LPARAM(0)) };
            }
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        LIVE.store(false, Ordering::SeqCst);
    }
}

pub fn listen(heard: impl Fn() + Send + Sync + 'static) -> Option<Listening> {
    if LIVE.swap(true, Ordering::SeqCst) {
        return None;
    }
    let heard: Heard = Arc::new(heard);
    let stop = Arc::new(AtomicBool::new(false));
    let hwnd = Arc::new(Mutex::new(None));
    let running = stop.clone();
    let window = hwnd.clone();
    let join = std::thread::Builder::new()
        .name("cp-session-lock".into())
        .spawn(move || pump(heard, running, window));
    let Ok(join) = join else {
        LIVE.store(false, Ordering::SeqCst);
        return None;
    };
    Some(Listening {
        stop,
        hwnd,
        join: Some(join),
    })
}

fn pump(heard: Heard, stop: Arc<AtomicBool>, window: Arc<Mutex<Option<isize>>>) {
    let class = w!("CoPandaSessionLock");
    let _ = CLASS.get_or_init(|| {
        let _ = unsafe {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                lpszClassName: class,
                ..Default::default()
            })
        };
    });
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            PCWSTR::null(),
            WS_OVERLAPPED,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    };
    let Ok(hwnd) = hwnd else {
        return;
    };
    if let Ok(mut slot) = window.lock() {
        *slot = Some(hwnd.0 as isize);
    }
    if unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) }.is_err() {
        let _ = unsafe { DestroyWindow(hwnd) };
        if let Ok(mut slot) = window.lock() {
            *slot = None;
        }
        return;
    }

    if let Ok(mut slot) = HELD.lock() {
        *slot = Some(heard);
    }

    let mut message = MSG::default();
    while !stop.load(Ordering::SeqCst) {
        let got = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if got.0 == 0 || got.0 == -1 {
            break;
        }
        if message.message == WM_QUIT {
            break;
        }
        let _ = unsafe { TranslateMessage(&message) };
        unsafe { DispatchMessageW(&message) };
    }

    let _ = unsafe { WTSUnRegisterSessionNotification(hwnd) };
    let _ = unsafe { DestroyWindow(hwnd) };
    if let Ok(mut slot) = window.lock() {
        *slot = None;
    }
    if let Ok(mut slot) = HELD.lock() {
        *slot = None;
    }
}

unsafe extern "system" fn wnd_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_WTSSESSION_CHANGE if wparam.0 == SESSION_LOCK => {
            if let Ok(slot) = HELD.lock() {
                if let Some(heard) = slot.as_ref() {
                    heard();
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
