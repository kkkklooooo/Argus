//! Argus patch: scoped thread-local native Windows key event context exposed
//! while `gpui-pre-windows` dispatches a keyboard message.
#[cfg(target_os = "windows")]
use std::cell::Cell;

/// Native Windows virtual key and modifier state of the keyboard message
/// currently being dispatched.
#[cfg(target_os = "windows")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsKeyEvent {
    /// Windows virtual-key code (`LOWORD(wParam)`).
    pub vk: u16,
    /// `true` for key-down (`WM_KEYDOWN` / `WM_SYSKEYDOWN`), `false` for key-up.
    pub down: bool,
    /// Whether Ctrl is held.
    pub ctrl: bool,
    /// Whether Alt is held.
    pub alt: bool,
    /// Whether Shift is held.
    pub shift: bool,
    /// Whether either Win key is held.
    pub win: bool,
}

#[cfg(target_os = "windows")]
thread_local! {
    static CURRENT_WINDOWS_KEY_EVENT: Cell<Option<WindowsKeyEvent>> = const { Cell::new(None) };
}

#[cfg(target_os = "windows")]
struct RestoreWindowsKeyEvent(Option<WindowsKeyEvent>);

#[cfg(target_os = "windows")]
impl Drop for RestoreWindowsKeyEvent {
    fn drop(&mut self) {
        CURRENT_WINDOWS_KEY_EVENT.set(self.0);
    }
}

/// Runs `f` with `event` installed as the current thread's native Windows key
/// event, restoring the previous value when `f` returns or unwinds.
#[cfg(target_os = "windows")]
pub fn with_windows_key_event<R>(event: WindowsKeyEvent, f: impl FnOnce() -> R) -> R {
    let _restore = RestoreWindowsKeyEvent(CURRENT_WINDOWS_KEY_EVENT.replace(Some(event)));
    f()
}

/// Returns the native Windows key event currently being dispatched on this
/// thread, or `None` outside native key dispatch (such as synthetic input).
#[cfg(target_os = "windows")]
pub fn current_windows_key_event() -> Option<WindowsKeyEvent> {
    CURRENT_WINDOWS_KEY_EVENT.get()
}
