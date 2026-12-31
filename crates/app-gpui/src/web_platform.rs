#![cfg(target_family = "wasm")]

//! Browser platform adapters implementing `umuryango_core_domain::platform`
//! traits (`WebStorage`, `WebClock`, `WebOpenUrl`) plus optional Screen Wake Lock
//! (`WebKeepAwake`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use umuryango_core_domain::platform::{PlatformClock, PlatformStorage, PlatformUrlOpener};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;

/// Browser `localStorage` adapter with an in-memory `HashMap` fallback
/// when browser storage is restricted, disabled, or quota-exceeded.
#[derive(Debug, Default)]
pub struct WebStorage {
    fallback: HashMap<String, String>,
}

impl WebStorage {
    pub fn new() -> Self {
        Self::default()
    }

    fn browser_storage() -> Option<web_sys::Storage> {
        web_sys::window().and_then(|w| w.local_storage().ok().flatten())
    }
}

impl PlatformStorage for WebStorage {
    fn get(&self, key: &str) -> Option<String> {
        if let Some(storage) = Self::browser_storage()
            && let Ok(Some(val)) = storage.get_item(key)
        {
            return Some(val);
        }
        self.fallback.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.fallback.insert(key.to_string(), value.to_string());
        if let Some(storage) = Self::browser_storage() {
            // Best-effort write to localStorage; fallback HashMap still holds the value
            // if storage is full or blocked in private browsing.
            let _ = storage.set_item(key, value);
        }
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), String> {
        self.fallback.remove(key);
        if let Some(storage) = Self::browser_storage() {
            let _ = storage.remove_item(key);
        }
        Ok(())
    }
}

/// Browser wall-clock adapter backed by `js_sys::Date::now()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct WebClock;

impl PlatformClock for WebClock {
    fn now_millis(&self) -> f64 {
        js_sys::Date::now()
    }
}

/// Browser external-link opener using `window.open(url, "_blank", "noopener,noreferrer")`.
#[derive(Debug, Clone, Copy, Default)]
pub struct WebOpenUrl;

impl PlatformUrlOpener for WebOpenUrl {
    fn open_url(&self, url: &str) -> Result<(), String> {
        let window = web_sys::window().ok_or_else(|| "No browser window available".to_string())?;
        window
            .open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer")
            .map(|_| ())
            .map_err(|err| format!("window.open failed: {:?}", err))
    }
}

/// Optional Screen Wake Lock manager that requests a screen wake lock via
/// `navigator.wakeLock.request("screen")` and re-acquires it on `visibilitychange`.
pub struct WebKeepAwake {
    sentinel: Rc<RefCell<Option<JsValue>>>,
    _visibility_listener: Option<Closure<dyn FnMut(web_sys::Event)>>,
}

impl WebKeepAwake {
    pub fn start() -> Self {
        let sentinel: Rc<RefCell<Option<JsValue>>> = Rc::new(RefCell::new(None));
        Self::request_lock(Rc::clone(&sentinel));

        let listener = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| {
                let sentinel_ref = Rc::clone(&sentinel);
                let cb = Closure::wrap(Box::new(move |_event: web_sys::Event| {
                    if let Some(doc) = web_sys::window().and_then(|w| w.document())
                        && let Ok(vis) =
                            js_sys::Reflect::get(doc.as_ref(), &"visibilityState".into())
                        && vis.as_string().as_deref() == Some("visible")
                    {
                        Self::request_lock(Rc::clone(&sentinel_ref));
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);

                let target: &web_sys::EventTarget = doc.as_ref();
                if target
                    .add_event_listener_with_callback(
                        "visibilitychange",
                        cb.as_ref().unchecked_ref(),
                    )
                    .is_ok()
                {
                    Some(cb)
                } else {
                    None
                }
            });

        Self {
            sentinel,
            _visibility_listener: listener,
        }
    }

    fn request_lock(sentinel_slot: Rc<RefCell<Option<JsValue>>>) {
        spawn_local(async move {
            let Some(window) = web_sys::window() else {
                return;
            };
            let nav = window.navigator();
            let Ok(wake_lock) = js_sys::Reflect::get(nav.as_ref(), &"wakeLock".into()) else {
                return;
            };
            if wake_lock.is_undefined() || wake_lock.is_null() {
                return;
            }
            let Ok(req_fn) = js_sys::Reflect::get(&wake_lock, &"request".into()) else {
                return;
            };
            let Ok(func) = req_fn.dyn_into::<js_sys::Function>() else {
                return;
            };
            let Ok(promise_val) = func.call1(&wake_lock, &"screen".into()) else {
                return;
            };
            let Ok(promise) = promise_val.dyn_into::<js_sys::Promise>() else {
                return;
            };
            if let Ok(val) = wasm_bindgen_futures::JsFuture::from(promise).await {
                *sentinel_slot.borrow_mut() = Some(val);
            }
        });
    }

    pub fn is_active(&self) -> bool {
        self.sentinel.borrow().is_some()
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebCheckPhoneResponse {
    pub exists: bool,
    pub normalized_phone: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebGoogleStartResponse {
    pub auth_url: String,
    pub state: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebGoogleProfilePrefill {
    pub full_name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub google_signup_token: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebAuthResponse {
    pub token: String,
    #[serde(default)]
    pub user: Option<umuryango_core_domain::models::User>,
    #[serde(default)]
    pub user_id: Option<uuid::Uuid>,
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub locale: Option<umuryango_i18n::Locale>,
    #[serde(default)]
    pub families: Vec<umuryango_core_domain::models::FamilyWithRole>,
    #[serde(default)]
    pub pending_invites: Vec<umuryango_core_domain::models::PendingFamilyInvite>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebGooglePollResponse {
    pub status: String,
    #[serde(default)]
    pub auth: Option<WebAuthResponse>,
    #[serde(default)]
    pub is_new_account: bool,
    #[serde(default)]
    pub needs_registration: bool,
    #[serde(default)]
    pub google_profile: Option<WebGoogleProfilePrefill>,
    #[serde(default)]
    pub linked_user: Option<umuryango_core_domain::models::User>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct WebApiErrorBody {
    #[serde(default)]
    message: String,
    #[serde(default)]
    error: String,
}

/// Returns `false` when the browser explicitly reports offline (`navigator.onLine === false`).
pub fn is_browser_online() -> bool {
    web_sys::window()
        .map(|w| w.navigator().on_line())
        .unwrap_or(true)
}

/// Sleeps for `ms` milliseconds inside the browser event loop.
pub async fn web_sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        } else {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// Executes a browser `fetch` request returning parsed JSON or `(http_status, user_message)`.
pub async fn web_fetch_json<T: serde::de::DeserializeOwned>(
    method: &str,
    url: &str,
    body_json: Option<&str>,
    auth_token: Option<&str>,
    locale: umuryango_i18n::Locale,
) -> Result<T, (u16, String)> {
    let window = web_sys::window().ok_or_else(|| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;

    let opts = web_sys::RequestInit::new();
    opts.set_method(method);
    opts.set_mode(web_sys::RequestMode::Cors);

    let headers = web_sys::Headers::new().map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    let _ = headers.set("Accept", "application/json");
    let _ = headers.set(
        "Accept-Language",
        match locale {
            umuryango_i18n::Locale::Rw => "rw",
            umuryango_i18n::Locale::En => "en",
        },
    );
    if let Some(token) = auth_token {
        let _ = headers.set("Authorization", &format!("Bearer {token}"));
    }
    if let Some(body) = body_json {
        let _ = headers.set("Content-Type", "application/json");
        opts.set_body(&JsValue::from_str(body));
    }
    opts.set_headers(headers.as_ref());

    let request = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;

    let resp_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| {
            (
                0u16,
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
            )
        })?;
    let resp: web_sys::Response = resp_value.dyn_into().map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;

    let status = resp.status();
    let text_promise = resp.text().map_err(|_| {
        (
            status,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    let text_val = wasm_bindgen_futures::JsFuture::from(text_promise)
        .await
        .map_err(|_| {
            (
                status,
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
            )
        })?;
    let text = text_val.as_string().unwrap_or_default();

    if !resp.ok() {
        let msg = serde_json::from_str::<WebApiErrorBody>(&text)
            .ok()
            .and_then(|b| {
                if !b.message.trim().is_empty() {
                    Some(b.message)
                } else if !b.error.trim().is_empty() {
                    Some(b.error)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| umuryango_i18n::t(locale, |m| m.errors.network_offline));
        return Err((status, msg));
    }

    serde_json::from_str::<T>(&text).map_err(|e| (status, format!("Invalid server response: {e}")))
}

/// Opens a browser `<input type="file" accept="image/...">` dialog and returns
/// `Ok(Some((filename, bytes)))` when the user selects an image, or `Ok(None)` if cancelled.
pub async fn web_pick_image_file() -> Result<Option<(String, Vec<u8>)>, String> {
    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document".to_string())?;

    let el = document
        .create_element("input")
        .map_err(|e| format!("{e:?}"))?;
    let input: web_sys::HtmlInputElement = el
        .dyn_into()
        .map_err(|_| "Failed to create file input".to_string())?;
    input.set_type("file");
    input.set_accept("image/png,image/jpeg,image/webp,image/gif");
    let _ = input.set_attribute("style", "display:none");

    if let Some(body) = document.body() {
        let _ = body.append_child(&input);
    }

    let picked_file: std::rc::Rc<std::cell::RefCell<Option<web_sys::File>>> =
        std::rc::Rc::new(std::cell::RefCell::new(None));

    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let input_change = input.clone();
        let slot_change = picked_file.clone();
        let resolve_change = resolve.clone();
        let onchange = Closure::once_into_js(move || {
            let file = input_change.files().and_then(|list| list.get(0));
            *slot_change.borrow_mut() = file;
            input_change.remove();
            let _ = resolve_change.call0(&JsValue::NULL);
        });
        input.set_onchange(Some(onchange.unchecked_ref()));

        let input_cancel = input.clone();
        let resolve_cancel = resolve.clone();
        let oncancel = Closure::once_into_js(move || {
            input_cancel.remove();
            let _ = resolve_cancel.call0(&JsValue::NULL);
        });
        let _ = input.add_event_listener_with_callback("cancel", oncancel.unchecked_ref());

        input.click();
    });

    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    let file = picked_file.borrow_mut().take();
    let Some(file) = file else {
        return Ok(None);
    };

    let filename = {
        let n = file.name();
        if n.trim().is_empty() {
            "avatar.jpg".to_string()
        } else {
            n
        }
    };
    let buf_val = wasm_bindgen_futures::JsFuture::from(file.array_buffer())
        .await
        .map_err(|e| format!("{e:?}"))?;
    let bytes = js_sys::Uint8Array::new(&buf_val).to_vec();
    Ok(Some((filename, bytes)))
}

/// Uploads a binary file as `multipart/form-data` using browser `fetch()` + `FormData`.
pub async fn web_upload_multipart_file<T: serde::de::DeserializeOwned>(
    url: &str,
    field_name: &str,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
    auth_token: Option<&str>,
    locale: umuryango_i18n::Locale,
) -> Result<T, (u16, String)> {
    let window = web_sys::window().ok_or_else(|| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;

    let u8_arr = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&u8_arr.buffer());
    let blob_opts = web_sys::BlobPropertyBag::new();
    blob_opts.set_type(content_type);
    let blob = web_sys::Blob::new_with_buffer_source_sequence_and_options(&parts, &blob_opts)
        .map_err(|_| {
            (
                0u16,
                umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
            )
        })?;

    let form = web_sys::FormData::new().map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    form.append_with_blob_and_filename(field_name, &blob, filename)
        .map_err(|_| {
            (
                0u16,
                umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
            )
        })?;

    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_body(&form.into());

    let headers = web_sys::Headers::new().map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    let _ = headers.set("Accept", "application/json");
    let _ = headers.set(
        "Accept-Language",
        match locale {
            umuryango_i18n::Locale::Rw => "rw",
            umuryango_i18n::Locale::En => "en",
        },
    );
    if let Some(tok) = auth_token {
        let trimmed = tok.trim();
        if !trimmed.is_empty() {
            let _ = headers.set("Authorization", &format!("Bearer {trimmed}"));
        }
    }
    init.set_headers(&headers);

    let request = web_sys::Request::new_with_str_and_init(url, &init).map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    let resp_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| {
            (
                0u16,
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
            )
        })?;
    let resp: web_sys::Response = resp_value.dyn_into().map_err(|_| {
        (
            0u16,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;

    let status = resp.status();
    let text_promise = resp.text().map_err(|_| {
        (
            status,
            umuryango_i18n::t(locale, |m| m.errors.network_offline),
        )
    })?;
    let text_val = wasm_bindgen_futures::JsFuture::from(text_promise)
        .await
        .map_err(|_| {
            (
                status,
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
            )
        })?;
    let text = text_val.as_string().unwrap_or_default();

    if !(200..300).contains(&status) {
        let msg = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| {
                v.get("message")
                    .or_else(|| v.get("error"))
                    .and_then(|m| m.as_str())
                    .map(ToOwned::to_owned)
            })
            .unwrap_or_else(|| umuryango_i18n::t(locale, |m| m.errors.network_offline));
        return Err((status, msg));
    }

    serde_json::from_str::<T>(&text).map_err(|e| (status, format!("Invalid server response: {e}")))
}

fn build_web_notification(title: &str, body: &str, icon_url: Option<&str>, sound_enabled: bool) {
    let opts = web_sys::NotificationOptions::new();
    opts.set_body(body);
    let resolved_icon = icon_url
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && (s.starts_with("http://") || s.starts_with("https://") || s.starts_with('/'))
        })
        .unwrap_or("/branding/icon.png");
    opts.set_icon(resolved_icon);
    opts.set_silent(Some(!sound_enabled));
    let _ = web_sys::Notification::new_with_options(title, &opts);
}

/// Returns `true` when browser notification permission is currently `Granted`.
pub fn is_web_notification_granted() -> bool {
    web_sys::Notification::permission() == web_sys::NotificationPermission::Granted
}

/// Returns `true` when browser notification permission was explicitly `Denied`.
pub fn is_web_notification_denied() -> bool {
    web_sys::Notification::permission() == web_sys::NotificationPermission::Denied
}

/// Requests browser notification permission if not yet decided (`Default`).
pub fn request_web_notification_permission() {
    if web_sys::Notification::permission() != web_sys::NotificationPermission::Default {
        return;
    }
    if let Ok(promise) = web_sys::Notification::request_permission() {
        spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        });
    }
}

/// Displays a native browser notification via the Web Notifications API.
/// If permission is `Default`, requests permission first and displays on grant.
pub fn show_web_notification(title: &str, body: &str, icon_url: Option<&str>, sound_enabled: bool) {
    match web_sys::Notification::permission() {
        web_sys::NotificationPermission::Granted => {
            build_web_notification(title, body, icon_url, sound_enabled);
        }
        web_sys::NotificationPermission::Default => {
            let title = title.to_string();
            let body = body.to_string();
            let icon_url = icon_url.map(ToOwned::to_owned);
            if let Ok(promise) = web_sys::Notification::request_permission() {
                spawn_local(async move {
                    if let Ok(val) = wasm_bindgen_futures::JsFuture::from(promise).await
                        && val.as_string().as_deref() == Some("granted")
                    {
                        build_web_notification(&title, &body, icon_url.as_deref(), sound_enabled);
                    }
                });
            }
        }
        web_sys::NotificationPermission::Denied | _ => {}
    }
}
