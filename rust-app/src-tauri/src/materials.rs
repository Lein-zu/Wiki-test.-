//! Per-window composition, independent of workspace services and storage.
#[cfg(windows)]
mod native;

#[cfg(any(windows, test))]
trait Surface {
    fn backdrop(&self, mica: bool) -> bool;
    fn transparent(&self, transparent: bool) -> bool;
}

// The document stays opaque until BOTH operations succeed. On rollback the
// webview must cover the client area before removing its underlying material.
#[cfg(any(windows, test))]
fn apply(surface: &impl Surface, allowed: bool) -> (&'static str, bool) {
    let installed = allowed && surface.backdrop(true);
    if installed && surface.transparent(true) {
        return ("mica", true);
    }
    let opaque = surface.transparent(false);
    let cleared = surface.backdrop(false);
    if !opaque || (installed && !cleared) {
        ("unavailable", false)
    } else if !allowed {
        ("disabled", false)
    } else {
        // Live DOM displacement is independent of DWM's system backdrop API.
        ("opaque", true)
    }
}

#[tauri::command]
pub async fn configure_materials(window: tauri::WebviewWindow, enabled: bool) -> serde_json::Value {
    if window.label() != "main" {
        return serde_json::json!({"backdrop":"disabled","glass":false});
    }
    #[cfg(windows)]
    let (backdrop, glass) = native::configure(window, enabled).await;
    #[cfg(not(windows))]
    let (backdrop, glass) = {
        let _ = enabled;
        ("unsupported", false)
    };
    serde_json::json!({"backdrop":backdrop,"glass":glass})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Mock {
        fail: &'static str,
        calls: RefCell<Vec<&'static str>>,
    }

    impl Surface for Mock {
        fn backdrop(&self, mica: bool) -> bool {
            self.calls
                .borrow_mut()
                .push(if mica { "mica" } else { "off" });
            self.fail != "dwm" && (mica || self.fail != "rollback")
        }
        fn transparent(&self, transparent: bool) -> bool {
            let call = if transparent { "clear" } else { "solid" };
            self.calls.borrow_mut().push(call);
            self.fail != call && (call != "clear" || self.fail != "rollback")
        }
    }

    #[test]
    fn failed_rollback_does_not_claim_a_safe_surface() {
        let host = Mock {
            fail: "solid",
            ..Default::default()
        };
        assert_eq!(apply(&host, false), ("unavailable", false));
        let host = Mock {
            fail: "rollback",
            ..Default::default()
        };
        assert_eq!(apply(&host, true), ("unavailable", false));
        assert_eq!(host.calls.take(), ["mica", "clear", "solid", "off"]);
    }

    #[test]
    fn never_reveal_without_a_confirmed_backdrop_and_controller() {
        let host = Mock::default();
        assert_eq!(apply(&host, true), ("mica", true));
        assert_eq!(apply(&host, false), ("disabled", false));
        assert_eq!(host.calls.take(), ["mica", "clear", "solid", "off"]);
        let host = Mock {
            fail: "dwm",
            ..Default::default()
        };
        assert_eq!(apply(&host, true), ("opaque", true));
        assert_eq!(host.calls.take(), ["mica", "solid", "off"]);
        let host = Mock {
            fail: "clear",
            ..Default::default()
        };
        assert_eq!(apply(&host, true), ("opaque", true));
        assert_eq!(host.calls.take(), ["mica", "clear", "solid", "off"]);
    }
}
