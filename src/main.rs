#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod windows;

#[cfg(windows)]
fn main() {
    windows::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows 10/11 x64 전용입니다.");
}

#[cfg(any(windows, test))]
#[derive(Default)]
struct Mapping {
    held: bool,
    toggled: bool,
}

#[cfg(any(windows, test))]
#[derive(Debug, PartialEq)]
enum Action {
    Hangul,
    Caps,
}

#[cfg(any(windows, test))]
impl Mapping {
    fn caps(&mut self, down: bool, shift: bool) -> Option<Action> {
        if down {
            if self.held {
                return None;
            }
            self.held = true;
            self.toggled = shift;
            shift.then_some(Action::Caps)
        } else {
            let tap = self.held && !self.toggled;
            *self = Self::default();
            tap.then_some(Action::Hangul)
        }
    }

    fn shift_down(&mut self) -> Option<Action> {
        if self.held && !self.toggled {
            self.toggled = true;
            Some(Action::Caps)
        } else {
            None
        }
    }
}

#[cfg(any(windows, test))]
#[derive(Default)]
struct Shortcut {
    captured: Option<bool>,
}

#[cfg(any(windows, test))]
impl Shortcut {
    // Keep repeats and key-up paired with the initial key-down.
    fn consume(&mut self, down: bool, plain_alt: bool) -> bool {
        if down {
            *self.captured.get_or_insert(plain_alt)
        } else {
            self.captured.take().unwrap_or(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_tracks_modifier_changes() {
        let mut key = Shortcut::default();
        assert!(key.consume(true, true));
        assert!(key.consume(true, false));
        assert!(key.consume(false, false));
        assert!(!key.consume(true, false));
        assert!(!key.consume(true, true));
        assert!(!key.consume(false, true));
    }

    #[test]
    fn tap_and_repeat() {
        let mut m = Mapping::default();
        assert_eq!(m.caps(false, false), None);
        assert_eq!(m.caps(true, false), None);
        assert_eq!(m.caps(true, false), None);
        assert_eq!(m.caps(false, false), Some(Action::Hangul));
    }

    #[test]
    fn shift_first() {
        let mut m = Mapping::default();
        assert_eq!(m.shift_down(), None);
        assert_eq!(m.caps(true, true), Some(Action::Caps));
        assert_eq!(m.caps(true, true), None);
        assert_eq!(m.caps(false, false), None);
    }

    #[test]
    fn caps_first() {
        let mut m = Mapping::default();
        assert_eq!(m.caps(true, false), None);
        assert_eq!(m.shift_down(), Some(Action::Caps));
        assert_eq!(m.shift_down(), None);
        assert_eq!(m.caps(false, true), None);
    }
}
