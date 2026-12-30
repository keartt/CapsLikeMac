use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

// Registry bits follow this order. Append new entries without reordering.
pub const BINDINGS: &[(u16, bool, &str)] = &[
    (
        VK_CAPITAL,
        false,
        "Caps Lock\t한/영 · Shift 먼저 누르면 대소문자",
    ),
    (VK_C, false, "Alt + C\t복사"),
    (VK_V, false, "Alt + V\t붙여넣기"),
    (VK_Z, false, "Alt + Z\t실행 취소"),
    (VK_A, false, "Alt + A\t전체 선택"),
    (VK_X, false, "Alt + X\t잘라내기"),
    (VK_S, false, "Alt + S\t저장"),
    (VK_F, false, "Alt + F\t찾기"),
    (VK_W, false, "Alt + W\t탭 닫기"),
    (VK_T, false, "Alt + T\t새 탭"),
    (VK_N, false, "Alt + N\t새 창"),
    (VK_R, false, "Alt + R\t새로고침"),
    (VK_T, true, "Alt + Shift + T\t닫은 탭 복구"),
    (VK_LEFT, false, "Alt + ←\t줄 처음"),
    (VK_RIGHT, false, "Alt + →\t줄 끝"),
    (VK_Q, false, "Alt + Q\t창 닫기"),
    (VK_O, false, "Alt + O\t열기"),
    (VK_S, true, "Alt + Shift + S\t영역 캡처"),
    (VK_1, false, "Alt + 1\t첫 번째 탭"),
    (VK_2, false, "Alt + 2\t두 번째 탭"),
    (VK_3, false, "Alt + 3\t세 번째 탭"),
    (VK_4, false, "Alt + 4\t네 번째 탭"),
    (VK_5, false, "Alt + 5\t다섯 번째 탭"),
    (VK_6, false, "Alt + 6\t여섯 번째 탭"),
    (VK_7, false, "Alt + 7\t일곱 번째 탭"),
    (VK_8, false, "Alt + 8\t여덟 번째 탭"),
    (VK_9, false, "Alt + 9\t마지막 탭"),
];

#[derive(Default, Clone, Copy, PartialEq)]
enum Held {
    #[default]
    Up,
    Pass,
    Mapped(bool),
}

pub struct Mapping {
    held: [Held; 256],
}

impl Default for Mapping {
    fn default() -> Self {
        Self {
            held: [Held::Up; 256],
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Pass,
    Consume,
    Tap(u16),
    Chord(u16, u16),
}

impl Mapping {
    pub fn handle(
        &mut self,
        key: u16,
        down: bool,
        disabled: u32,
        pressed: impl Fn(u16) -> bool,
    ) -> Action {
        use Action::*;
        let Some(state) = self.held.get_mut(key as usize) else {
            return Pass;
        };
        if !down {
            return match std::mem::take(state) {
                Held::Mapped(_) => Consume,
                _ => Pass,
            };
        }
        if *state == Held::Pass {
            return Pass;
        }
        let first = *state == Held::Up;
        if first {
            *state = Held::Pass;
        }
        let fallback = if first { Pass } else { Consume };
        if !BINDINGS.iter().any(|&(k, _, _)| k == key) {
            return Pass;
        }
        let shift = pressed(VK_SHIFT);
        if key != VK_CAPITAL
            && (!pressed(VK_LMENU)
                || [VK_RMENU, VK_CONTROL, VK_LWIN, VK_RWIN]
                    .into_iter()
                    .any(pressed))
        {
            return fallback;
        }
        if !first
            && (*state != Held::Mapped(shift)
                || !matches!(key, VK_C | VK_V | VK_Z | VK_LEFT | VK_RIGHT))
        {
            return Consume;
        }
        let enabled = BINDINGS.iter().enumerate().any(|(i, &(k, s, _))| {
            k == key && (key == VK_CAPITAL || s == shift) && disabled & (1 << i) == 0
        });
        if !enabled {
            return fallback;
        }
        *state = Held::Mapped(shift);
        match key {
            VK_CAPITAL => Tap(if shift { VK_CAPITAL } else { VK_HANGUL }),
            VK_LEFT => Tap(VK_HOME),
            VK_RIGHT => Tap(VK_END),
            VK_Q => Chord(VK_LMENU, VK_F4),
            VK_S if shift => Chord(VK_LWIN, VK_S),
            _ => Chord(VK_LCONTROL, key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    #[test]
    fn caps_on_press_once() {
        let mut m = Mapping::default();
        assert_eq!(m.handle(VK_CAPITAL, true, 0, |_| false), Tap(VK_HANGUL));
        assert_eq!(m.handle(VK_CAPITAL, true, 0, |_| true), Consume);
        assert_eq!(m.handle(VK_CAPITAL, false, 0, |_| false), Consume);
        assert_eq!(
            m.handle(VK_CAPITAL, true, 0, |k| k == VK_SHIFT),
            Tap(VK_CAPITAL)
        );
        assert_eq!(m.handle(VK_CAPITAL, false, 1, |_| false), Consume);
        assert_eq!(m.handle(VK_CAPITAL, true, 1, |_| false), Pass);
    }
    #[test]
    fn independent_bindings() {
        assert!(BINDINGS.len() <= 32);
        for (i, &(key, shift, _)) in BINDINGS.iter().enumerate() {
            let pressed = |k| k == VK_LMENU || (shift && k == VK_SHIFT);
            let mut m = Mapping::default();
            assert_eq!(m.handle(key, true, 1 << i, pressed), Pass);
            assert_eq!(m.handle(key, true, 0, pressed), Pass);
            assert_eq!(m.handle(key, false, 0, pressed), Pass);
            assert_ne!(m.handle(key, true, !(1 << i), pressed), Pass);
            assert_eq!(m.handle(key, false, 0, |_| false), Consume);
        }
    }
    #[test]
    fn repeat_stays_with_initial_chord() {
        let mut m = Mapping::default();
        let alt = |k| k == VK_LMENU;
        assert_eq!(m.handle(VK_V, true, 0, alt), Chord(VK_LCONTROL, VK_V));
        assert_eq!(m.handle(VK_V, true, 0, alt), Chord(VK_LCONTROL, VK_V));
        assert_eq!(m.handle(VK_V, true, 0, |_| false), Consume);
        assert_eq!(m.handle(VK_V, false, 0, |_| false), Consume);
        assert_eq!(m.handle(VK_Q, true, 0, alt), Chord(VK_LMENU, VK_F4));
        assert_eq!(m.handle(VK_Q, true, 0, alt), Consume);
    }

    #[test]
    fn exact_modifiers() {
        let press =
            |key, mods: &[u16]| Mapping::default().handle(key, true, 0, |k| mods.contains(&k));
        for mods in [
            &[VK_RMENU][..],
            &[VK_LMENU, VK_RMENU],
            &[VK_LMENU, VK_CONTROL],
            &[VK_LMENU, VK_LWIN],
            &[VK_LMENU, VK_SHIFT],
        ] {
            assert_eq!(press(VK_C, mods), Pass);
        }
        let alt = &[VK_LMENU];
        assert_eq!(press(VK_NUMPAD1, alt), Pass);
        assert_eq!(press(VK_LEFT, alt), Tap(VK_HOME));
        assert_eq!(press(VK_RIGHT, alt), Tap(VK_END));
        assert_eq!(press(VK_Q, alt), Chord(VK_LMENU, VK_F4));
        assert_eq!(press(VK_S, alt), Chord(VK_LCONTROL, VK_S));
        assert_eq!(press(VK_S, &[VK_LMENU, VK_SHIFT]), Chord(VK_LWIN, VK_S));
        assert_eq!(press(VK_T, &[VK_LMENU, VK_SHIFT]), Chord(VK_LCONTROL, VK_T));
    }
}
