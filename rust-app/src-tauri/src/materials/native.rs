use super::Surface;
use futures_channel::oneshot;
use std::mem::size_of;
use std::ptr::{from_mut, from_ref};
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Controller2, COREWEBVIEW2_COLOR};
use windows::core::Interface;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmGetWindowAttribute, DwmIsCompositionEnabled,
    DwmSetWindowAttribute, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWM_SYSTEMBACKDROP_TYPE,
};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_REMOTESESSION};
use windows::UI::ViewManagement::{AccessibilitySettings, UISettings};

struct Desktop {
    hwnd: HWND,
    controller: ICoreWebView2Controller2,
}

fn preferences_allow() -> bool {
    // SAFETY: no borrowed buffers. All checks and COM calls run on the UI thread.
    unsafe {
        GetSystemMetrics(SM_REMOTESESSION) == 0
            && DwmIsCompositionEnabled().is_ok_and(|v| v.as_bool())
            && UISettings::new()
                .and_then(|ui| ui.AdvancedEffectsEnabled())
                .unwrap_or(false)
            && !AccessibilitySettings::new()
                .and_then(|ui| ui.HighContrast())
                .unwrap_or(true)
    }
}

impl Surface for Desktop {
    fn backdrop(&self, mica: bool) -> bool {
        // DWMWA_SYSTEMBACKDROP_TYPE is supported from build 22621. The API
        // result and readback are authoritative. No undocumented DWM IDs.
        let value = if mica { DWMSBT_MAINWINDOW } else { DWMSBT_NONE };
        let mut actual = DWMSBT_NONE;
        let attr = DWMWA_SYSTEMBACKDROP_TYPE;
        let bytes = size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32;
        let margins = MARGINS {
            cxLeftWidth: if mica { -1 } else { 0 },
            ..Default::default()
        };
        // SAFETY: this callback owns live Tauri handles and correctly sized
        // synchronous DWM input and output buffers. No pointer escapes.
        unsafe {
            if DwmSetWindowAttribute(self.hwnd, attr, from_ref(&value).cast(), bytes).is_err() {
                return false;
            }
            DwmExtendFrameIntoClientArea(self.hwnd, &margins).is_ok()
                && DwmGetWindowAttribute(self.hwnd, attr, from_mut(&mut actual).cast(), bytes)
                    .is_ok()
                && actual == value
        }
    }

    fn transparent(&self, transparent: bool) -> bool {
        let color = COREWEBVIEW2_COLOR {
            A: if transparent { 0 } else { 255 },
            R: 242,
            G: 235,
            B: 243,
        };
        let mut actual = COREWEBVIEW2_COLOR::default();
        // SAFETY: WebView2 controller stays on its apartment, with a live
        // output buffer. Only fully transparent or fully opaque alpha is valid.
        unsafe {
            self.controller.SetDefaultBackgroundColor(color).is_ok()
                && self.controller.DefaultBackgroundColor(&mut actual).is_ok()
                && actual.A == color.A
        }
    }
}

pub(super) async fn configure(window: tauri::WebviewWindow, enabled: bool) -> (&'static str, bool) {
    let fallback = ("unavailable", false);
    let (tx, rx) = oneshot::channel();
    let owner = window.clone();
    let scheduled = window.with_webview(move |view| {
        let result = match (owner.hwnd(), view.controller().cast()) {
            (Ok(hwnd), Ok(controller)) => super::apply(
                &Desktop { hwnd, controller },
                enabled && preferences_allow(),
            ),
            _ => fallback,
        };
        let _ = tx.send(result);
    });
    if scheduled.is_err() {
        return fallback;
    }
    rx.await.unwrap_or(fallback)
}
