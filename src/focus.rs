//! Asks the window manager to give the game window keyboard focus at start-up.
//!
//! miniquad maps and raises the window but never asks for focus, so window
//! managers with focus-stealing prevention (e.g. Cinnamon/Muffin) leave focus
//! on the terminal that ran `cargo run`. This sends an EWMH `_NET_ACTIVE_WINDOW`
//! request marked as coming from a pager, which window managers honour.
//!
//! Only X11 is handled; elsewhere this does nothing.

#[cfg(target_os = "linux")]
mod x11 {
    use macroquad::miniquad::native::linux_x11::libx11::*;
    use std::ffi::{CString, c_int, c_long, c_uchar, c_ulong, c_void};
    use std::ptr;

    /// Reads a property of `window` if it has the given format. Xlib hands
    /// back format-32 items as c_ulong and format-8 items as bytes, so `T`
    /// must be c_ulong for format 32 and u8 for format 8.
    unsafe fn get_property<T: Copy>(
        x: &LibX11,
        display: *mut Display,
        window: Window,
        property: Atom,
        want_format: c_int,
    ) -> Vec<T> {
        let mut actual_type: Atom = 0;
        let mut format = 0;
        let mut count: c_ulong = 0;
        let mut after: c_ulong = 0;
        let mut data: *mut c_uchar = ptr::null_mut();
        unsafe {
            let status = (x.XGetWindowProperty)(
                display,
                window,
                property,
                0,
                4096,
                0,
                AnyPropertyType,
                &mut actual_type,
                &mut format,
                &mut count,
                &mut after,
                &mut data,
            );
            if status != Success || data.is_null() {
                return Vec::new();
            }
            let items = if format == want_format {
                std::slice::from_raw_parts(data as *const T, count as usize).to_vec()
            } else {
                Vec::new()
            };
            (x.XFree)(data as *mut c_void);
            items
        }
    }

    /// Returns true once the request has been sent (or can never be sent).
    pub fn try_focus(title: &str) -> bool {
        let Ok(mut x) = LibX11::try_load() else {
            return true;
        };
        unsafe {
            let display = (x.XOpenDisplay)(ptr::null());
            if display.is_null() {
                return true;
            }
            let atom = |x: &mut LibX11, name: &str| {
                let name = CString::new(name).unwrap();
                (x.XInternAtom)(display, name.as_ptr(), 0)
            };
            let client_list = atom(&mut x, "_NET_CLIENT_LIST");
            let net_wm_name = atom(&mut x, "_NET_WM_NAME");
            let wm_name = atom(&mut x, "WM_NAME");
            let active = atom(&mut x, "_NET_ACTIVE_WINDOW");
            // Xlib's DefaultRootWindow macro, which miniquad's bindings lack.
            let d = &*(display as _XPrivDisplay);
            let root = (*d.screens.offset(d.default_screen as isize)).root;

            let clients: Vec<c_ulong> = get_property(&x, display, root, client_list, 32);
            let target = clients.into_iter().find(|&w| {
                [net_wm_name, wm_name]
                    .iter()
                    .any(|&prop| get_property::<u8>(&x, display, w, prop, 8) == title.as_bytes())
            });

            if let Some(window) = target {
                let mut event: XEvent = std::mem::zeroed();
                event.xclient = XClientMessageEvent {
                    type_0: ClientMessage,
                    serial: 0,
                    send_event: 1,
                    display,
                    window,
                    message_type: active,
                    format: 32,
                    data: ClientMessageData {
                        // Source 2 = pager; timestamp 0 = CurrentTime.
                        l: [2 as c_long, 0, 0, 0, 0],
                    },
                };
                (x.XSendEvent)(
                    display,
                    root,
                    0,
                    SubstructureRedirectMask | SubstructureNotifyMask,
                    &mut event,
                );
                (x.XFlush)(display);
            }
            (x.XCloseDisplay)(display);
            target.is_some()
        }
    }
}

/// Call once per frame for the first frames; it retries until the window
/// manager lists the window, then stops.
pub struct FocusRequest {
    frames_left: u32,
}

impl FocusRequest {
    pub fn new() -> Self {
        Self { frames_left: 120 }
    }

    pub fn poll(&mut self, _title: &str) {
        if self.frames_left == 0 {
            return;
        }
        self.frames_left -= 1;
        #[cfg(target_os = "linux")]
        if self.frames_left.is_multiple_of(5) && x11::try_focus(_title) {
            self.frames_left = 0;
        }
        #[cfg(not(target_os = "linux"))]
        {
            self.frames_left = 0;
        }
    }
}
