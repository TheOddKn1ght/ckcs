//! AppKit icon updates, called only on the application main thread.
use std::ffi::{c_char, c_void};

type Object = *mut c_void;
#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Object;
    fn sel_registerName(name: *const c_char) -> Object;
    fn objc_msgSend();
}

pub fn set_dock_icon(bytes: &'static [u8]) {
    // Each cast matches the specific Objective-C method signature. NSData copies
    // the PNG bytes; NSApplication retains the image before we release our owner.
    unsafe {
        let send: unsafe extern "C" fn(Object, Object) -> Object =
            std::mem::transmute(objc_msgSend as *const ());
        let data_send: unsafe extern "C" fn(Object, Object, *const u8, usize) -> Object =
            std::mem::transmute(objc_msgSend as *const ());
        let image_send: unsafe extern "C" fn(Object, Object, Object) -> Object =
            std::mem::transmute(objc_msgSend as *const ());
        let void_send: unsafe extern "C" fn(Object, Object, Object) =
            std::mem::transmute(objc_msgSend as *const ());
        let release: unsafe extern "C" fn(Object, Object) =
            std::mem::transmute(objc_msgSend as *const ());
        let data = data_send(
            objc_getClass(c"NSData".as_ptr()),
            sel_registerName(c"dataWithBytes:length:".as_ptr()),
            bytes.as_ptr(),
            bytes.len(),
        );
        let image = send(
            objc_getClass(c"NSImage".as_ptr()),
            sel_registerName(c"alloc".as_ptr()),
        );
        let image = image_send(image, sel_registerName(c"initWithData:".as_ptr()), data);
        if !image.is_null() {
            let app = send(
                objc_getClass(c"NSApplication".as_ptr()),
                sel_registerName(c"sharedApplication".as_ptr()),
            );
            void_send(
                app,
                sel_registerName(c"setApplicationIconImage:".as_ptr()),
                image,
            );
            release(image, sel_registerName(c"release".as_ptr()));
        }
    }
}
