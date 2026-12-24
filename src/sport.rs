//! Die Disziplin gilt für das gesamte Rennen, auch im KI-Feld.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Sport {
    #[default]
    Rodel,
    Schi,
}
thread_local! { static ACTIVE: Cell<Sport>=const {Cell::new(Sport::Rodel)}; }

pub fn active() -> Sport {
    ACTIVE.get()
}
pub fn ski() -> bool {
    active() == Sport::Schi
}

impl Sport {
    pub fn name(self) -> &'static str {
        match self {
            Self::Schi => "Schi",
            Self::Rodel => "Rodel",
        }
    }
    pub fn activate(self) {
        ACTIVE.set(self);
    }
    pub fn during<T>(self, f: impl FnOnce() -> T) -> T {
        struct Restore(Sport);
        impl Drop for Restore {
            fn drop(&mut self) {
                self.0.activate();
            }
        }
        let _restore = Restore(ACTIVE.replace(self));
        f()
    }
}
