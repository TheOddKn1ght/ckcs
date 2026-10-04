use crate::core::{KeyClass, PressedKeys, Runtime};
use std::{
    cell::Cell,
    ptr,
    sync::{atomic::Ordering, Arc},
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};
struct Context {
    runtime: Arc<Runtime>,
    pressed: PressedKeys,
}
thread_local! { static CONTEXT:Cell<*mut Context>=const { Cell::new(ptr::null_mut()) }; }
fn class(code: usize) -> KeyClass {
    match code {
        0x20 => KeyClass::Space,
        0x0d => KeyClass::Enter,
        0x08 => KeyClass::Backspace,
        _ => KeyClass::Ordinary,
    }
}
unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let event = &*(lparam as *const KBDLLHOOKSTRUCT);
        if event.flags & LLKHF_INJECTED == 0 {
            let kind = wparam as u32;
            if matches!(kind, WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP) {
                CONTEXT.with(|cell| {
                    if let Some(ctx) = cell.get().as_mut() {
                        let virtual_key = event.vkCode as usize;
                        // Distinguish main/keypad Enter and other extended keys.
                        let key = if event.scanCode == 0 {
                            512 + virtual_key
                        } else {
                            (event.scanCode as usize & 255)
                                + if event.flags & LLKHF_EXTENDED != 0 {
                                    256
                                } else {
                                    0
                                }
                        };
                        let down = kind == WM_KEYDOWN || kind == WM_SYSKEYDOWN;
                        if let Some(sound) =
                            ctx.pressed
                                .event(&ctx.runtime, key, class(virtual_key), down, false)
                        {
                            ctx.runtime.send(sound);
                        }
                    }
                });
            }
        }
    }
    CallNextHookEx(ptr::null_mut(), code, wparam, lparam)
}
pub fn run(runtime: Arc<Runtime>) {
    loop {
        let mut ctx = Box::new(Context {
            runtime: runtime.clone(),
            pressed: PressedKeys::new(),
        });
        CONTEXT.with(|cell| cell.set(&mut *ctx));
        let handle = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(ptr::null()), 0)
        };
        if handle.is_null() {
            CONTEXT.with(|cell| cell.set(ptr::null_mut()));
            runtime.capture_status(
                "unavailable",
                "Windows keyboard capture could not start. Retry or restart CKCS.",
            );
            thread::sleep(Duration::from_secs(2));
            continue;
        }
        runtime.capture_status(
            "ready",
            "Listening across your apps. Protected Windows screens remain silent.",
        );
        let retry = runtime.retry.load(Ordering::Relaxed);
        loop {
            let mut message = unsafe { std::mem::zeroed::<MSG>() };
            while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            if runtime.retry.load(Ordering::Relaxed) != retry {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        unsafe {
            UnhookWindowsHookEx(handle);
        }
        CONTEXT.with(|cell| cell.set(ptr::null_mut()));
        runtime.reset();
    }
}
