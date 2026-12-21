//! Native Mica is a window effect, never a CSS blur. The frontend stays opaque
//! until DWM confirms the documented main-window backdrop attribute.
use serde_json::{json, Value};

fn reply(active: bool, message: impl Into<String>) -> Value {
    json!({"active": active, "message": message.into()})
}

#[tauri::command]
pub async fn set_native_mica(window: tauri::WebviewWindow, enabled: bool) -> Value {
    if window.label() != "main" {
        return reply(false, "Native Mica is only available on the main window.");
    }
    #[cfg(windows)]
    {
        match tauri::async_runtime::spawn_blocking(move || windows::apply(&window, enabled)).await {
            Ok(result) => result,
            Err(error) => reply(false, format!("Native Mica task failed: {error}")),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        reply(
            false,
            "Native Windows Mica is unavailable on this operating system.",
        )
    }
}

#[cfg(windows)]
mod windows {
    use super::reply;
    use serde_json::Value;
    use std::{
        ffi::c_void,
        mem::size_of,
        ptr::null_mut,
        sync::{mpsc, Mutex},
        time::Duration,
    };
    use tauri::{
        utils::config::WindowEffectsConfig,
        window::{Effect, EffectsBuilder},
        Manager, WebviewWindow,
    };
    use windows_sys::Win32::{
        Foundation::HWND,
        Graphics::Dwm::{DwmGetWindowAttribute, DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE},
        System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
        UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETHIGHCONTRAST},
    };

    static REQUEST: Mutex<()> = Mutex::new(());

    // Win32 HIGHCONTRASTW (winuser.h). Only dwFlags is read; the scheme
    // pointer is initialized to null and is not dereferenced.
    #[repr(C)]
    struct HighContrast {
        size: u32,
        flags: u32,
        scheme: *mut u16,
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn system_allows_mica() -> Result<(), String> {
        let mut contrast = HighContrast {
            size: size_of::<HighContrast>() as u32,
            flags: 0,
            scheme: null_mut(),
        };
        // SAFETY: the initialized C-layout buffer is valid for this synchronous call.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contrast.size,
                (&mut contrast as *mut HighContrast).cast(),
                0,
            )
        };
        if ok == 0 {
            return Err("Could not read Windows high-contrast preference.".into());
        }
        const HCF_HIGHCONTRASTON: u32 = 1;
        if contrast.flags & HCF_HIGHCONTRASTON != 0 {
            return Err("Windows high-contrast mode is enabled.".into());
        }

        let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let name = wide("EnableTransparency");
        let mut value: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: both strings are null-terminated and the DWORD buffer is valid.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut value as *mut u32).cast::<c_void>(),
                &mut size,
            )
        };
        if status != 0 || size != size_of::<u32>() as u32 {
            return Err(format!(
                "Could not read Windows transparency preference (Win32 {status})."
            ));
        }
        if value != 1 {
            return Err("Windows transparency effects are disabled.".into());
        }
        Ok(())
    }

    fn read_backdrop(window: &WebviewWindow) -> Result<i32, String> {
        let handle = window.hwnd().map_err(|error| error.to_string())?;
        let mut value = 0i32;
        // SAFETY: hwnd belongs to this live window and the output storage
        // matches DWM_SYSTEMBACKDROP_TYPE.
        let status = unsafe {
            DwmGetWindowAttribute(
                handle.0 as HWND,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                (&mut value as *mut i32).cast(),
                size_of::<i32>() as u32,
            )
        };
        if status < 0 {
            Err(format!(
                "DWMWA_SYSTEMBACKDROP_TYPE readback failed (HRESULT 0x{:08X}); Windows 11 build 22621+ is required.",
                status as u32
            ))
        } else {
            Ok(value)
        }
    }

    // Read on the event-loop thread, after the previously queued Tauri effect.
    // Tauri 2.13.1 set_effects only reports dispatch, not DWM success.
    fn backdrop(window: &WebviewWindow) -> Result<i32, String> {
        let (send, receive) = mpsc::sync_channel(1);
        let target = window.clone();
        window
            .run_on_main_thread(move || {
                let _ = send.send(read_backdrop(&target));
            })
            .map_err(|error| format!("DWM readback dispatch failed: {error}"))?;
        receive
            .recv_timeout(Duration::from_secs(3))
            .map_err(|error| format!("DWM readback timed out: {error}"))?
    }

    fn clear(window: &WebviewWindow, reason: String, current: i32) -> Value {
        if current != DWMSBT_MAINWINDOW {
            return reply(false, reason);
        }
        if let Err(error) = window.set_effects(None::<WindowEffectsConfig>) {
            return reply(
                false,
                format!("{reason} Mica clear dispatch failed: {error}"),
            );
        }
        match backdrop(window) {
            Ok(value) if value != DWMSBT_MAINWINDOW => reply(false, reason),
            Ok(value) => reply(false, format!("{reason} Mica clear readback: {value}.")),
            Err(error) => reply(false, format!("{reason} Mica clear readback: {error}")),
        }
    }

    pub(super) fn apply(window: &WebviewWindow, enabled: bool) -> Value {
        let Ok(_request) = REQUEST.lock() else {
            return reply(false, "Native Mica request lock unavailable.");
        };
        if !window
            .app_handle()
            .config()
            .app
            .windows
            .iter()
            .any(|config| config.label == "main" && config.transparent)
        {
            return reply(
                false,
                "The main window is not configured for transparent composition.",
            );
        }

        // Do not use undocumented Windows 11 21H2 attributes. The readback
        // also ensures Windows 10 and unsupported sessions fail closed.
        let current = match backdrop(window) {
            Ok(value) => value,
            Err(error) => return reply(false, error),
        };
        if !enabled {
            return clear(window, "Native Mica is off.".into(), current);
        }
        if let Err(reason) = system_allows_mica() {
            return clear(window, reason, current);
        }

        if current != DWMSBT_MAINWINDOW {
            let effects = EffectsBuilder::new().effect(Effect::Mica).build();
            if let Err(error) = window.set_effects(effects) {
                return reply(false, format!("Tauri Mica dispatch failed: {error}"));
            }
        }
        match backdrop(window) {
            Ok(DWMSBT_MAINWINDOW) => reply(true, "Native Windows Mica backdrop is configured."),
            Ok(value) => {
                let _ = window.set_effects(None::<WindowEffectsConfig>);
                reply(
                    false,
                    format!("DWM did not select the Mica backdrop (readback {value})."),
                )
            }
            Err(error) => {
                let _ = window.set_effects(None::<WindowEffectsConfig>);
                reply(false, error)
            }
        }
    }
}
