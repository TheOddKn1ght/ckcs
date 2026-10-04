use crate::core::{KeyClass, PressedKeys, Runtime};
use std::{
    ffi::c_void,
    ptr,
    sync::{atomic::Ordering, Arc},
    thread,
    time::Duration,
};
type Ref = *mut c_void;
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        mask: u64,
        callback: extern "C" fn(Ref, u32, Ref, Ref) -> Ref,
        user: Ref,
    ) -> Ref;
    fn CGEventTapEnable(tap: Ref, enable: bool);
    fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    fn CGEventGetFlags(event: Ref) -> u64;
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopDefaultMode: Ref;
    fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    fn CFMachPortIsValid(port: Ref) -> bool;
    fn CFRunLoopGetCurrent() -> Ref;
    fn CFRunLoopAddSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRemoveSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRunInMode(mode: Ref, seconds: f64, return_after_source: bool) -> i32;
    fn CFRelease(value: Ref);
}
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn IsSecureEventInputEnabled() -> bool;
}
struct Context {
    runtime: Arc<Runtime>,
    pressed: PressedKeys,
    physical: [bool; 256],
    tap: Ref,
    secure: bool,
}
fn class(code: usize) -> KeyClass {
    match code {
        49 => KeyClass::Space,
        36 | 76 => KeyClass::Enter,
        51 => KeyClass::Backspace,
        _ => KeyClass::Ordinary,
    }
}
extern "C" fn callback(_proxy: Ref, kind: u32, event: Ref, user: Ref) -> Ref {
    // SAFETY: Context stays alive for the lifetime of this thread's event tap.
    let ctx = unsafe { &mut *(user as *mut Context) };
    if kind >= u32::MAX - 1 {
        ctx.runtime.reset();
        ctx.pressed.clear();
        ctx.physical.fill(false);
        unsafe {
            CGEventTapEnable(ctx.tap, true);
        }
        return event;
    }
    if ctx.secure || event.is_null() {
        return event;
    }
    let code = unsafe { CGEventGetIntegerValueField(event, 9) } as usize;
    if code >= 256 {
        return event;
    }
    let repeat = unsafe { CGEventGetIntegerValueField(event, 8) } != 0;
    let down = match kind {
        10 => true,
        11 => false,
        12 => {
            let flags = unsafe { CGEventGetFlags(event) };
            let mask = match code {
                56 | 60 => 1 << 17,
                59 | 62 => 1 << 18,
                58 | 61 => 1 << 19,
                54 | 55 => 1 << 20,
                63 => 1 << 23,
                57 => 1 << 16,
                _ => return event,
            };
            // Caps Lock reports a state change rather than a regular up/down pair.
            if code == 57 {
                for down in [true, false] {
                    if let Some(sound) =
                        ctx.pressed
                            .event(&ctx.runtime, code, class(code), down, false)
                    {
                        ctx.runtime.send(sound);
                    }
                }
                return event;
            }
            flags & mask != 0 && !ctx.physical[code]
        }
        _ => return event,
    };
    ctx.physical[code] = down;
    if let Some(sound) = ctx
        .pressed
        .event(&ctx.runtime, code, class(code), down, repeat)
    {
        ctx.runtime.send(sound);
    }
    event // listenOnly: input is never changed or suppressed.
}
pub fn request_permission() {
    unsafe {
        CGRequestListenEventAccess();
    }
}
pub fn run(runtime: Arc<Runtime>) {
    loop {
        if !unsafe { CGPreflightListenEventAccess() } {
            runtime.capture_status("permission", "Allow CKCS in System Settings → Privacy & Security → Input Monitoring, then retry. macOS may require restarting CKCS.");
            runtime.reset();
            thread::sleep(Duration::from_secs(1));
            continue;
        }
        let mut ctx = Box::new(Context {
            runtime: runtime.clone(),
            pressed: PressedKeys::new(),
            physical: [false; 256],
            tap: ptr::null_mut(),
            secure: false,
        });
        let tap = unsafe {
            CGEventTapCreate(
                1,
                0,
                1,
                (1 << 10) | (1 << 11) | (1 << 12),
                callback,
                (&mut *ctx as *mut Context).cast(),
            )
        };
        if tap.is_null() {
            runtime.capture_status(
                "permission",
                "Keyboard capture could not start. Check Input Monitoring permission and retry.",
            );
            thread::sleep(Duration::from_secs(2));
            continue;
        }
        ctx.tap = tap;
        let source = unsafe { CFMachPortCreateRunLoopSource(ptr::null_mut(), tap, 0) };
        if source.is_null() {
            unsafe {
                CFRelease(tap);
            }
            runtime.capture_status("unavailable", "Could not connect the keyboard event loop.");
            thread::sleep(Duration::from_secs(2));
            continue;
        }
        let run_loop = unsafe { CFRunLoopGetCurrent() };
        unsafe {
            CFRunLoopAddSource(run_loop, source, kCFRunLoopDefaultMode);
            CGEventTapEnable(tap, true);
        }
        let retry = runtime.retry.load(Ordering::Relaxed);
        loop {
            let secure = unsafe { IsSecureEventInputEnabled() };
            if secure != ctx.secure {
                ctx.secure = secure;
                runtime.reset();
                ctx.pressed.clear();
                ctx.physical.fill(false);
            }
            if secure {
                runtime.capture_status(
                    "paused",
                    "macOS Secure Input is active. Sounds resume when protected input ends.",
                );
            } else {
                runtime.capture_status(
                    "ready",
                    "Listening across your apps. Protected system input may remain silent.",
                );
            }
            unsafe {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.25, false);
            }
            if !unsafe { CFMachPortIsValid(tap) } || runtime.retry.load(Ordering::Relaxed) != retry
            {
                break;
            }
        }
        runtime.reset();
        unsafe {
            CGEventTapEnable(tap, false);
            CFRunLoopRemoveSource(run_loop, source, kCFRunLoopDefaultMode);
            CFRelease(source);
            CFRelease(tap);
        }
    }
}
