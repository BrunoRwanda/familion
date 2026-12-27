//! WebAssembly entry point for mounting the full GPUI app in the browser.

use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WASM_INITIALIZED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static KEEP_AWAKE_HANDLE: std::cell::RefCell<Option<crate::web_platform::WebKeepAwake>> =
        const { std::cell::RefCell::new(None) };
}

/// Starts the full GPUI application in the browser.
///
/// Guards against double-initialization, sets up panic/log hooks, initializes
/// the single-threaded web runtime, registers embedded assets & fonts, applies
/// the initial dark/light theme passed from JS, and mounts `RootView`.
#[wasm_bindgen]
pub fn run(dark: Option<bool>) -> Result<(), JsValue> {
    #[cfg(target_arch = "wasm32")]
    {
        use crate::RootView;
        use crate::assets::AppAssets;
        use crate::state::AppState;
        use crate::theme::{SemanticTheme, ThemeMode, archivo_font_bytes};
        use crate::web_platform::{WebKeepAwake, WebStorage};
        use gpui_kit::AppContext;
        use umuryango_core_domain::platform::PlatformStorage;

        let already_init = WASM_INITIALIZED.with(|flag| {
            if flag.get() {
                true
            } else {
                flag.set(true);
                false
            }
        });
        if already_init {
            web_sys::console::warn_1(&JsValue::from_str(
                "Familion WASM runtime already initialized; ignoring duplicate run() call.",
            ));
            return Ok(());
        }

        gpui_kit::platform::web_init();

        let mut storage = WebStorage::new();
        let mut state = AppState::default();

        // Apply theme from JS (or fall back to persisted localStorage preference)
        let theme_mode = match dark {
            Some(true) => {
                let _ = storage.set("familion_theme", "dark");
                ThemeMode::Dark
            }
            Some(false) => {
                let _ = storage.set("familion_theme", "light");
                ThemeMode::Light
            }
            None => match storage.get("familion_theme").as_deref() {
                Some("dark") => ThemeMode::Dark,
                _ => ThemeMode::Light,
            },
        };
        state.theme_mode = theme_mode;
        state.theme = SemanticTheme::from_config_with_radius(
            &state.theme_config,
            state.theme_mode,
            state.radius_preset.base_px(),
        );

        KEEP_AWAKE_HANDLE.with(|slot| {
            *slot.borrow_mut() = Some(WebKeepAwake::start());
        });

        let app = gpui_kit::platform::single_threaded_web().with_assets(AppAssets);
        app.run(move |cx| {
            gpui_kit::init(cx);

            if let Err(e) = cx.text_system().add_fonts(archivo_font_bytes()) {
                web_sys::console::warn_1(&JsValue::from_str(&format!(
                    "Failed to load bundled Archivo fonts into WASM GPUI: {:?}",
                    e
                )));
            }

            let initial_bounds = web_sys::window().and_then(|win| {
                let w = win.inner_width().ok()?.as_f64()? as f32;
                let h = win.inner_height().ok()?.as_f64()? as f32;
                if w >= 1.0 && h >= 1.0 {
                    Some(gpui_kit::WindowBounds::Windowed(gpui_kit::Bounds::new(
                        gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)),
                        gpui_kit::size(gpui_kit::px(w), gpui_kit::px(h)),
                    )))
                } else {
                    None
                }
            });

            let options = gpui_kit::WindowOptions {
                titlebar: None,
                window_bounds: initial_bounds,
                ..Default::default()
            };

            let _ = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| RootView::new_wasm(state, window, cx))
            });
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = dark;
    }

    Ok(())
}

/// Legacy compatibility entry point that mounts onto `<canvas>` by ID.
#[wasm_bindgen]
pub fn mount_gpui_app(_canvas_id: &str) -> Result<(), JsValue> {
    run(None)
}
