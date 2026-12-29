use std::sync::Arc;
use winit::{event::WindowEvent, window::Window};

pub struct Pointer {
    state: Visibility,
    #[cfg(target_os = "linux")]
    arrow: Option<x11::Arrow>,
}

#[derive(Default)]
struct Visibility {
    unfocused: bool,
    visible: Option<bool>,
    refresh: bool,
    moved: bool,
}

impl Visibility {
    fn observe(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::Focused(focus) => {
                self.unfocused = !focus;
                self.refresh = true;
            }
            WindowEvent::CursorEntered { .. } => self.refresh = true,
            WindowEvent::CursorLeft { .. } | WindowEvent::RedrawRequested => self.moved = false,
            // Sofort bei der ersten Bewegung, höchstens einmal pro Bild.
            WindowEvent::CursorMoved { .. } if !self.moved && !self.unfocused => {
                self.moved = true;
                self.refresh = true;
            }
            _ => {}
        }
    }

    fn change(&mut self, menu: bool, dialog_returned: bool) -> Option<bool> {
        let show = self.unfocused || menu;
        let refresh = std::mem::take(&mut self.refresh) || dialog_returned;
        let changed = self.visible.replace(show) != Some(show);
        (changed || (show && refresh)).then_some(show)
    }
}

impl Pointer {
    pub fn new(window: &Arc<Window>, menu: bool) -> Self {
        let mut pointer = Self {
            state: Visibility::default(),
            #[cfg(target_os = "linux")]
            arrow: x11::Arrow::new(window),
        };
        pointer.sync(window, menu, false);
        pointer
    }

    pub fn observe(&mut self, event: &WindowEvent) {
        self.state.observe(event);
    }

    pub fn sync(&mut self, window: &Window, menu: bool, dialog_returned: bool) {
        let Some(show) = self.state.change(menu, dialog_returned) else {
            return;
        };
        window.set_cursor_visible(show);
        #[cfg(target_os = "linux")]
        if let Some(arrow) = self.arrow.as_ref().filter(|_| show) {
            arrow.restore();
        }
    }
}

// winit ignoriert unter X11 ein wiederholtes set_cursor_visible(true).
// Den nativen Pfeil aus dem aktiven Theme einmal laden und direkt am
// Spielfenster setzen. Kein unsichtbarer Zwischenzustand beim Zurückkehren.
#[cfg(target_os = "linux")]
mod x11 {
    use super::*;
    use winit::raw_window_handle::{
        HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
    };
    use x11_dl::{xcursor::Xcursor, xlib};

    pub(super) struct Arrow {
        _window: Arc<Window>,
        xlib: xlib::Xlib,
        display: *mut xlib::Display,
        window: xlib::Window,
        cursor: xlib::Cursor,
    }

    impl Arrow {
        pub(super) fn new(window: &Arc<Window>) -> Option<Self> {
            let RawDisplayHandle::Xlib(d) = window.display_handle().ok()?.as_raw() else {
                return None;
            };
            let RawWindowHandle::Xlib(w) = window.window_handle().ok()?.as_raw() else {
                return None;
            };
            let display = d.display?.as_ptr().cast();
            let xlib = xlib::Xlib::open().ok()?;
            let theme = Xcursor::open().ok()?;
            // SAFETY: Beide Handles kommen vom selben lebenden winit-Fenster.
            // Das Arc hält die Verbindung bis nach XFreeCursor am Leben.
            let cursor = unsafe { (theme.XcursorLibraryLoadCursor)(display, c"default".as_ptr()) };
            if cursor == 0 {
                return None;
            }
            Some(Self {
                _window: window.clone(),
                xlib,
                display,
                window: w.window,
                cursor,
            })
        }

        pub(super) fn restore(&self) {
            // SAFETY: Fenster und Cursor gehören zu dieser Verbindung.
            unsafe {
                (self.xlib.XDefineCursor)(self.display, self.window, self.cursor);
                (self.xlib.XFlush)(self.display);
            }
        }
    }

    impl Drop for Arrow {
        fn drop(&mut self) {
            // SAFETY: Einmalige Freigabe auf derselben Verbindung, bevor _window fällt.
            unsafe { (self.xlib.XFreeCursor)(self.display, self.cursor) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::{dpi::PhysicalPosition, event::DeviceId};

    #[test]
    fn focus_and_hover_never_hide_a_menu_cursor() {
        let mut state = Visibility::default();
        assert_eq!(state.change(false, false), Some(false));
        state.observe(&WindowEvent::Focused(false));
        assert_eq!(state.change(false, false), Some(true));
        state.observe(&WindowEvent::Focused(true));
        assert_eq!(state.change(true, false), Some(true));
        let device_id = DeviceId::dummy();
        state.observe(&WindowEvent::CursorEntered { device_id });
        assert_eq!(state.change(true, false), Some(true));
        for i in 0..5 {
            state.observe(&WindowEvent::CursorMoved {
                device_id,
                position: PhysicalPosition::new(300., 200.),
            });
            assert_eq!(state.change(true, false), (i == 0).then_some(true));
        }
        state.observe(&WindowEvent::RedrawRequested);
        assert_eq!(state.change(true, false), None);
        assert_eq!(state.change(true, true), Some(true));
        assert_eq!(state.change(false, false), Some(false));
        state.observe(&WindowEvent::CursorEntered { device_id });
        assert_eq!(state.change(false, false), None);
        assert_eq!(state.change(true, false), Some(true));
    }
}
