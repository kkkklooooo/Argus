//! Exposes the active Win32 virtual key and modifier state to GPUI listeners
//! while dispatching a native keyboard message, without altering Win32 message
//! routing or subclass ordering.
use gpui::{WindowsKeyEvent, with_windows_key_event};
use windows::Win32::Foundation::WPARAM;

use crate::{HiLoWord, current_modifiers};

pub(super) fn with_key_event<R>(wparam: WPARAM, down: bool, f: impl FnOnce() -> R) -> R {
    let modifiers = current_modifiers();
    with_windows_key_event(
        WindowsKeyEvent {
            vk: wparam.loword(),
            down,
            ctrl: modifiers.control,
            alt: modifiers.alt,
            shift: modifiers.shift,
            win: modifiers.platform,
        },
        f,
    )
}

#[cfg(test)]
mod tests {
    use super::with_key_event;
    use gpui::current_windows_key_event;
    use windows::Win32::Foundation::WPARAM;

    #[test]
    fn key_event_context_preserves_vk_and_restores_nested_scope() {
        assert!(current_windows_key_event().is_none());
        let observed = with_key_event(WPARAM(0x60), true, || {
            let down = current_windows_key_event().map(|e| (e.vk, e.down));
            let nested = with_key_event(WPARAM(0x60), false, || {
                current_windows_key_event().map(|e| (e.vk, e.down))
            });
            let restored = current_windows_key_event().map(|e| (e.vk, e.down));
            (down, nested, restored)
        });
        assert!(current_windows_key_event().is_none());
        assert_eq!(
            observed,
            (Some((0x60, true)), Some((0x60, false)), Some((0x60, true)))
        );
    }
}
