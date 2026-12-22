//! VibeHex: Labs › Stop shortcut in the shortcut state machine: a key that
//! finishes the recording in any mode, and never cancels it.

use super::*;

impl DictationHotkey {
    /// Labs › Stop shortcut, or `None` while it is off.
    pub fn set_stop(&mut self, stop: Option<RuntimeHotkey>) {
        self.stop = stop;
    }

    /// Whether this press is the stop shortcut's, alone or beside this
    /// machine's own held modifiers.
    pub(super) fn stop_pressed(&self, code: u16, flags: u64) -> bool {
        self.stop
            .is_some_and(|stop| stop.matches_key_press_beside(code, flags, self.binding))
    }

    /// Finishes the recording when a fresh key press is the stop shortcut's,
    /// also while the shortcut's own modifiers are still held; the tap kept
    /// the key from the app in front. It comes before Escape's and Return's
    /// rules for a held capture, which apply while it is off.
    pub(super) fn stop_shortcut(&mut self, event: InputEvent) -> Option<HotkeyAction> {
        let InputEvent::Key {
            code,
            down: true,
            flags,
        } = event
        else {
            return None;
        };
        if !self.is_recording() || !self.stop_pressed(code, flags) {
            return None;
        }
        tracing::info!(
            shortcut = "dictation",
            key_code = code,
            "stop shortcut finished"
        );
        // Labs › Stop immediately covers a locked Toggle capture's stop key
        // as it does the shortcut's own stopping press.
        let now_locked = self.toggle && self.is_locked();
        self.state = State::Dirty;
        Some(if now_locked && (self.toggle_stop_immediately)() {
            HotkeyAction::FinishNow
        } else {
            HotkeyAction::Finish
        })
    }
}
