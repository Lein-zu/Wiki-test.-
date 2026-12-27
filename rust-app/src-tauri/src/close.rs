//! A cached clean flag cannot authorize a later close. Match one reply to one
//! OS request, independent of the workspace mutex and any blocking disk work.
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{Manager, Window, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[derive(Default)]
pub(crate) struct Guard {
    serial: AtomicU32,
    active: AtomicU32,
}

const PROMPT: u32 = u32::MAX;

impl Guard {
    fn start(&self) -> Option<u32> {
        let id = self.serial.fetch_add(1, Ordering::Relaxed) % (PROMPT - 1) + 1;
        self.active
            .compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| id)
    }

    fn claim(&self, id: u32) -> bool {
        id != 0
            && id != PROMPT
            && self
                .active
                .compare_exchange(id, PROMPT, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
    }

    fn reset(&self) {
        self.active.store(0, Ordering::Release);
    }
}

fn finish(window: &Window, ticket: u32, pending: bool) -> bool {
    let guard = window.state::<Guard>();
    if !guard.claim(ticket) {
        return false;
    }
    if !pending && window.destroy().is_ok() {
        return true;
    }
    let target = window.clone();
    window
        .dialog()
        .message("Work may be unsaved or its status is unknown. Closing may lose edits.")
        .title("Close Loreforge?")
        .parent(window)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Close anyway".into(),
            "Keep working".into(),
        ))
        .show(move |close| {
            if !close || target.destroy().is_err() {
                target.state::<Guard>().reset();
            }
        });
    false
}

#[tauri::command]
pub(crate) fn confirm_close(window: Window, ticket: u32, pending: bool) -> bool {
    finish(&window, ticket, pending)
}

pub(crate) fn on_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    api.prevent_close();
    let Some(ticket) = window.state::<Guard>().start() else {
        return;
    };
    let script = format!("({})({ticket})", include_str!("close_probe.js"));
    let sent = window
        .get_webview_window(window.label())
        .is_some_and(|webview| webview.eval(script).is_ok());
    if !sent {
        finish(window, ticket, true);
        return;
    }
    let target = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        finish(&target, ticket, true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_clean_reply_cannot_bypass_a_timeout_or_later_request() {
        let guard = Guard::default();
        assert!(!guard.claim(0));
        let old = guard.start().unwrap();
        assert!(guard.start().is_none());
        assert!(guard.claim(old));
        assert!(!guard.claim(old));
        assert!(!guard.claim(PROMPT));
        guard.reset();
        let next = guard.start().unwrap();
        assert!(!guard.claim(old));
        assert!(guard.claim(next));
    }
}
