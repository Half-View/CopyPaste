//! Screen lock: know when the Mac login screen has taken the session.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFBooleanRef = *const c_void;
type CFNotificationCenterRef = *mut c_void;
type CFNotificationObserver = *const c_void;
type CFNotificationName = CFStringRef;

unsafe extern "C" {
    fn CGSessionCopyCurrentDictionary() -> CFDictionaryRef;
    fn CFDictionaryGetValue(the_dict: CFDictionaryRef, key: *const c_void) -> *const c_void;
    fn CFRelease(cf: CFTypeRef);
    fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> u8;
    static kCFBooleanTrue: CFBooleanRef;

    fn CFNotificationCenterGetDistributedCenter() -> CFNotificationCenterRef;
    fn CFNotificationCenterAddObserver(
        center: CFNotificationCenterRef,
        observer: CFNotificationObserver,
        callout: Option<
            unsafe extern "C" fn(
                CFNotificationCenterRef,
                *mut c_void,
                CFNotificationName,
                *const c_void,
                CFDictionaryRef,
            ),
        >,
        name: CFStringRef,
        object: *const c_void,
        suspension_behavior: i32,
    );
    fn CFNotificationCenterRemoveObserver(
        center: CFNotificationCenterRef,
        observer: CFNotificationObserver,
        name: CFNotificationName,
        object: *const c_void,
    );
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const i8,
        encoding: u32,
    ) -> CFStringRef;
    fn CFRunLoopRunInMode(mode: CFStringRef, seconds: f64, return_after_source_handled: u8) -> i32;
    static kCFRunLoopDefaultMode: CFStringRef;
}

const UTF8: u32 = 0x0800_0100;
/// Deliver immediately even when the app is suspended in the background.
const DELIVER_IMMEDIATELY: i32 = 4;

type Heard = Arc<dyn Fn() + Send + Sync + 'static>;

static LIVE: AtomicBool = AtomicBool::new(false);
static HELD: Mutex<Option<Heard>> = Mutex::new(None);

/// True when the login/lock screen owns the session.
#[must_use]
pub fn locked() -> bool {
    let dict = unsafe { CGSessionCopyCurrentDictionary() };
    if dict.is_null() {
        return false;
    }
    let key = c_string("CGSSessionScreenIsLocked");
    let value = unsafe { CFDictionaryGetValue(dict, key as *const c_void) };
    let on = !value.is_null()
        && unsafe { CFEqual(value, kCFBooleanTrue as CFTypeRef) } != 0;
    unsafe {
        CFRelease(dict as CFTypeRef);
        CFRelease(key as CFTypeRef);
    }
    on
}

pub struct Listening {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    name: CFStringRef,
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if !self.name.is_null() {
            let center = unsafe { CFNotificationCenterGetDistributedCenter() };
            unsafe {
                CFNotificationCenterRemoveObserver(
                    center,
                    std::ptr::null(),
                    self.name,
                    std::ptr::null(),
                );
                CFRelease(self.name as CFTypeRef);
            }
            self.name = std::ptr::null();
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        LIVE.store(false, Ordering::SeqCst);
        if let Ok(mut slot) = HELD.lock() {
            *slot = None;
        }
    }
}

pub fn listen(heard: impl Fn() + Send + Sync + 'static) -> Option<Listening> {
    if LIVE.swap(true, Ordering::SeqCst) {
        return None;
    }
    let heard: Heard = Arc::new(heard);
    if let Ok(mut slot) = HELD.lock() {
        *slot = Some(heard);
    }
    let name = c_string("com.apple.screenIsLocked");
    if name.is_null() {
        LIVE.store(false, Ordering::SeqCst);
        return None;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let running = stop.clone();
    // Observer token must stay stable; we pass a dangling-but-unique address via Listening later.
    // Register with null observer id keyed by name only — remove uses the same name.
    let center = unsafe { CFNotificationCenterGetDistributedCenter() };
    unsafe {
        CFNotificationCenterAddObserver(
            center,
            std::ptr::null(),
            Some(locked_note),
            name,
            std::ptr::null(),
            DELIVER_IMMEDIATELY,
        );
    }
    let join = std::thread::Builder::new()
        .name("cp-session-lock".into())
        .spawn(move || {
            while !running.load(Ordering::SeqCst) {
                unsafe {
                    CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.25, 0);
                }
            }
        });
    let Ok(join) = join else {
        let center = unsafe { CFNotificationCenterGetDistributedCenter() };
        unsafe {
            CFNotificationCenterRemoveObserver(
                center,
                std::ptr::null(),
                name,
                std::ptr::null(),
            );
            CFRelease(name as CFTypeRef);
        }
        if let Ok(mut slot) = HELD.lock() {
            *slot = None;
        }
        LIVE.store(false, Ordering::SeqCst);
        return None;
    };
    Some(Listening {
        stop,
        join: Some(join),
        name,
    })
}

fn c_string(said: &str) -> CFStringRef {
    let mut bytes = said.as_bytes().to_vec();
    bytes.push(0);
    unsafe { CFStringCreateWithCString(std::ptr::null(), bytes.as_ptr().cast(), UTF8) }
}

unsafe extern "C" fn locked_note(
    _center: CFNotificationCenterRef,
    _observer: *mut c_void,
    _name: CFNotificationName,
    _object: *const c_void,
    _info: CFDictionaryRef,
) {
    if let Ok(slot) = HELD.lock() {
        if let Some(heard) = slot.as_ref() {
            heard();
        }
    }
}

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
