//! Die Disziplin gilt für das gesamte Rennen, auch bei lokaler KI und im LAN.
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
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Rodel),
            1 => Some(Self::Schi),
            _ => None,
        }
    }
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
