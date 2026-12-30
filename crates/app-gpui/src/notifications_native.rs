//! Native Android notification channels, FCM token sync, offline reminder scheduling,
//! permission handling, and notification-tap deep-link navigation for `RootView`.
//!
//! On Windows, macOS, Linux, and WebAssembly targets, platform dispatchers compile to
//! zero-cost no-op stubs while preserving pure scheduling and deep-link parsing helpers
//! for cross-platform unit tests.

#[cfg(feature = "native")]
use std::sync::{Arc, Mutex, OnceLock};

use chrono::{DateTime, Local, NaiveTime, TimeZone, Utc};
use gpui_kit::Context;
use serde::Serialize;
#[cfg(all(target_os = "android", feature = "native"))]
use tracing::warn;
#[cfg(all(target_os = "android", feature = "native"))]
use umuryango_core_domain::models::RegisterPushTokenRequest;
use umuryango_core_domain::models::{
    Loan, LoanStatus, NotificationPreferences, Project, ProjectItemKind, RecurringRule,
};
use umuryango_i18n::{Locale, t, t_args, t_dyn};

use crate::RootView;
use crate::state::{CommitSubTab, MoneyTab, Screen};

const MAX_SCHEDULED_REMINDERS: usize = 64;
const CHANNEL_PLANS_REMINDERS: &str = "plans_reminders";

/// Show an immediate OS desktop notification on Windows, macOS, and Linux.
///
/// Uses `avatar_url` when available (downloaded & cached locally for Windows
/// WinRT toast notifications), falling back to the embedded Familion app logo.
/// Runs on a background thread so WinRT / D-Bus / HTTP I/O never blocks the UI.
/// No-op on Android, WASM, and non-`native` builds.
pub fn show_desktop_notification(
    title: &str,
    body: &str,
    avatar_url: Option<&str>,
    sound_enabled: bool,
) {
    #[cfg(all(
        feature = "native",
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    {
        let title = title.to_string();
        let body = body.to_string();
        let avatar_url = avatar_url
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        std::thread::spawn(move || {
            let mut notif = notify_rust::Notification::new();
            notif.summary(&title).body(&body).appname("Familion");
            if let Some(icon_path) = resolve_desktop_icon_path(avatar_url.as_deref()) {
                notif.icon(&icon_path.to_string_lossy());
            }
            #[cfg(not(target_os = "windows"))]
            if sound_enabled {
                notif.sound_name("message-new-instant");
            }
            #[cfg(target_os = "windows")]
            let _ = sound_enabled;
            if let Err(err) = notif.show() {
                tracing::warn!(error = %err, "Failed to show desktop notification");
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web_platform::show_web_notification(title, body, avatar_url, sound_enabled);
    }
    #[cfg(all(feature = "native", not(target_arch = "wasm32"), target_os = "android"))]
    {
        let _ = avatar_url;
        show_android_system_notification(
            "money_activity",
            title,
            body,
            "notifications",
            None,
            sound_enabled,
        );
    }
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "native")))]
    {
        let _ = (title, body, avatar_url, sound_enabled);
    }
}

#[cfg(all(
    feature = "native",
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
fn ensure_desktop_logo_path() -> Option<std::path::PathBuf> {
    static LOGO_PATH: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    LOGO_PATH
        .get_or_init(|| {
            const LOGO_BYTES: &[u8] = include_bytes!("../assets/icons/icon-256.png");
            let path = std::env::temp_dir().join("familion-notif-logo.png");
            if !path.exists() && std::fs::write(&path, LOGO_BYTES).is_err() {
                return None;
            }
            Some(path)
        })
        .clone()
}

#[cfg(all(
    feature = "native",
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
fn resolve_desktop_icon_path(avatar_url: Option<&str>) -> Option<std::path::PathBuf> {
    if let Some(raw) = avatar_url {
        if raw.starts_with("http://") || raw.starts_with("https://") {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            std::hash::Hash::hash(raw, &mut hasher);
            let hash = std::hash::Hasher::finish(&hasher);
            let cache_path =
                std::env::temp_dir().join(format!("familion-notif-avatar-{hash:016x}.png"));
            if cache_path.exists() {
                return Some(cache_path);
            }
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                && let Ok(client) = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(3))
                    .build()
                && let Ok(resp) = rt.block_on(client.get(raw).send())
                && resp.status().is_success()
                && let Ok(bytes) = rt.block_on(resp.bytes())
                && !bytes.is_empty()
                && std::fs::write(&cache_path, &bytes).is_ok()
            {
                return Some(cache_path);
            }
        } else {
            let local = std::path::PathBuf::from(raw);
            if local.exists() {
                return Some(local);
            }
        }
    }
    ensure_desktop_logo_path()
}

#[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidNotificationSignal {
    FcmToken(String),
    PermissionResult(bool),
    TapDeepLink {
        target_screen: String,
        item_id: Option<String>,
    },
}

#[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
pub trait AndroidNotificationBridge: Send + Sync {
    fn has_permission(&self) -> bool;
    fn request_permission(&self) -> Result<(), String>;
    fn fetch_fcm_token(&self) -> Result<(), String>;
    fn sync_reminders_json(&self, reminders_json: &str) -> Result<(), String>;
    fn cancel_all_reminders(&self) -> Result<(), String>;
    fn consume_launch_deep_link(&self) -> Option<(String, Option<String>)>;
    fn show_system_notification(
        &self,
        channel_id: &str,
        notification_id: i32,
        title: &str,
        body: &str,
        target_screen: &str,
        item_id: Option<&str>,
        high_priority: bool,
    ) -> Result<(), String>;
}

#[cfg(all(target_os = "android", feature = "native"))]
fn show_android_system_notification(
    channel_id: &str,
    title: &str,
    body: &str,
    target_screen: &str,
    item_id: Option<&str>,
    high_priority: bool,
) {
    use std::sync::atomic::{AtomicI32, Ordering};
    static NEXT_NOTIFICATION_ID: AtomicI32 = AtomicI32::new(10_000);

    let Some(bridge) = ANDROID_NOTIFICATION_BRIDGE.get() else {
        warn!("Android notification bridge is unavailable");
        return;
    };
    let notification_id = NEXT_NOTIFICATION_ID.fetch_add(1, Ordering::Relaxed);
    if let Err(err) = bridge.show_system_notification(
        channel_id,
        notification_id,
        title,
        body,
        target_screen,
        item_id,
        high_priority,
    ) {
        warn!("Failed to show Android system notification: {err}");
    }
}

#[cfg(feature = "native")]
static ANDROID_NOTIFICATION_BRIDGE: OnceLock<Arc<dyn AndroidNotificationBridge>> = OnceLock::new();

#[cfg(feature = "native")]
static ANDROID_NOTIFICATION_SIGNAL_TX: OnceLock<
    Mutex<Option<tokio::sync::mpsc::UnboundedSender<AndroidNotificationSignal>>>,
> = OnceLock::new();

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn register_android_notification_bridge(bridge: Arc<dyn AndroidNotificationBridge>) -> bool {
    ANDROID_NOTIFICATION_BRIDGE.set(bridge).is_ok()
}

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn install_android_notification_channel()
-> tokio::sync::mpsc::UnboundedReceiver<AndroidNotificationSignal> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let cell = ANDROID_NOTIFICATION_SIGNAL_TX.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = cell.lock() {
        *guard = Some(tx);
    }
    rx
}

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn send_notification_signal(signal: AndroidNotificationSignal) {
    if let Some(cell) = ANDROID_NOTIFICATION_SIGNAL_TX.get()
        && let Ok(guard) = cell.lock()
        && let Some(ref tx) = *guard
    {
        let _ = tx.send(signal);
    }
}

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn notify_android_fcm_token(token: String) {
    let cleaned = token.trim().to_string();
    if !cleaned.is_empty() {
        send_notification_signal(AndroidNotificationSignal::FcmToken(cleaned));
    }
}

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn notify_android_permission_result(granted: bool) {
    send_notification_signal(AndroidNotificationSignal::PermissionResult(granted));
}

#[cfg(feature = "native")]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn notify_android_notification_tap(target_screen: String, item_id: Option<String>) {
    let target = target_screen.trim().to_string();
    if target.is_empty() {
        return;
    }
    let clean_item_id = item_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    send_notification_signal(AndroidNotificationSignal::TapDeepLink {
        target_screen: target,
        item_id: clean_item_id,
    });
}

#[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
pub fn parse_notification_tap_json(raw: &str) -> Option<(String, Option<String>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    let target_screen = val
        .get("target_screen")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_string();
    let item_id = val
        .get("item_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Some((target_screen, item_id))
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn has_notification_permission() -> bool {
    ANDROID_NOTIFICATION_BRIDGE
        .get()
        .is_some_and(|bridge| bridge.has_permission())
}

#[cfg(not(all(target_os = "android", feature = "native")))]
pub fn has_notification_permission() -> bool {
    true
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn request_notification_permission() -> Result<(), String> {
    let Some(bridge) = ANDROID_NOTIFICATION_BRIDGE.get() else {
        return Err("Android notification bridge is unavailable".to_string());
    };
    bridge.request_permission()
}

#[cfg(not(all(target_os = "android", feature = "native")))]
#[allow(dead_code)]
pub fn request_notification_permission() -> Result<(), String> {
    Ok(())
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn fetch_android_fcm_token() -> Result<(), String> {
    let Some(bridge) = ANDROID_NOTIFICATION_BRIDGE.get() else {
        return Err("Android notification bridge is unavailable".to_string());
    };
    bridge.fetch_fcm_token()
}

#[cfg(not(all(target_os = "android", feature = "native")))]
#[allow(dead_code)]
pub fn fetch_android_fcm_token() -> Result<(), String> {
    Ok(())
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn sync_android_reminders_json(reminders_json: &str) -> Result<(), String> {
    let Some(bridge) = ANDROID_NOTIFICATION_BRIDGE.get() else {
        return Err("Android notification bridge is unavailable".to_string());
    };
    bridge.sync_reminders_json(reminders_json)
}

#[cfg(not(all(target_os = "android", feature = "native")))]
#[allow(dead_code)]
pub fn sync_android_reminders_json(_reminders_json: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn cancel_all_android_reminders() -> Result<(), String> {
    let Some(bridge) = ANDROID_NOTIFICATION_BRIDGE.get() else {
        return Err("Android notification bridge is unavailable".to_string());
    };
    bridge.cancel_all_reminders()
}

#[cfg(not(all(target_os = "android", feature = "native")))]
#[allow(dead_code)]
pub fn cancel_all_android_reminders() -> Result<(), String> {
    Ok(())
}

#[cfg(all(target_os = "android", feature = "native"))]
pub fn consume_launch_deep_link() -> Option<(String, Option<String>)> {
    ANDROID_NOTIFICATION_BRIDGE
        .get()
        .and_then(|bridge| bridge.consume_launch_deep_link())
}

#[cfg(not(all(target_os = "android", feature = "native")))]
#[allow(dead_code)]
pub fn consume_launch_deep_link() -> Option<(String, Option<String>)> {
    None
}

#[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
pub fn parse_notification_target(target_screen: &str) -> Screen {
    match target_screen.trim().to_ascii_lowercase().as_str() {
        "projects" => Screen::Projects,
        "money" | "transactions" | "loans" => Screen::Transactions,
        _ => Screen::Notifications,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduledReminderPayload {
    pub id: i32,
    pub trigger_at_epoch_ms: i64,
    pub channel: &'static str,
    pub title: String,
    pub body: String,
    pub target_screen: &'static str,
    pub item_id: String,
}

fn stable_reminder_id(tag: &[u8], id: uuid::Uuid) -> i32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &byte in tag.iter().chain(id.as_bytes().iter()) {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    let positive = (hash & 0x7FFF_FFFF) as i32;
    if positive == 0 { 1 } else { positive }
}

fn parse_hh_mm(raw: Option<&str>) -> NaiveTime {
    if let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty())
        && let Ok(parsed) = NaiveTime::parse_from_str(s, "%H:%M")
    {
        return parsed;
    }
    NaiveTime::from_hms_opt(9, 0, 0).expect("09:00 is a valid NaiveTime")
}

fn local_epoch_ms(date: chrono::NaiveDate, time: NaiveTime) -> Option<i64> {
    let naive = date.and_time(time);
    Local
        .from_local_datetime(&naive)
        .earliest()
        .or_else(|| Local.from_local_datetime(&naive).latest())
        .map(|dt| dt.timestamp_millis())
}

#[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
pub fn collect_scheduled_reminders(
    projects: &[Project],
    recurring_rules: &[RecurringRule],
    loans: &[Loan],
    prefs: &NotificationPreferences,
    locale: Locale,
    now_utc: DateTime<Utc>,
) -> Vec<ScheduledReminderPayload> {
    if !prefs.phone_notifications_enabled || !prefs.reminders_enabled {
        return Vec::new();
    }

    let now_ms = now_utc.timestamp_millis();
    let title = t(locale, |m| m.notifications.push_title_plans_reminders);
    let mut out = Vec::new();

    for project in projects {
        if project.is_completed
            || !matches!(
                project.item_kind,
                ProjectItemKind::Event | ProjectItemKind::Task
            )
        {
            continue;
        }
        let Some(date) = project.target_end_date else {
            continue;
        };
        let time = parse_hh_mm(project.target_time.as_deref());
        let Some(trigger_ms) = local_epoch_ms(date, time) else {
            continue;
        };
        if trigger_ms <= now_ms {
            continue;
        }
        out.push(ScheduledReminderPayload {
            id: stable_reminder_id(b"project", project.id),
            trigger_at_epoch_ms: trigger_ms,
            channel: CHANNEL_PLANS_REMINDERS,
            title: title.clone(),
            body: t_args(
                locale,
                |m| m.notifications.push_reminder_project,
                &[("title", &project.name)],
            ),
            target_screen: "projects",
            item_id: project.id.to_string(),
        });
    }

    let default_morning = parse_hh_mm(None);

    for rule in recurring_rules {
        if !rule.is_active {
            continue;
        }
        let Some(trigger_ms) = local_epoch_ms(rule.next_due_date, default_morning) else {
            continue;
        };
        if trigger_ms <= now_ms {
            continue;
        }
        out.push(ScheduledReminderPayload {
            id: stable_reminder_id(b"recurring", rule.id),
            trigger_at_epoch_ms: trigger_ms,
            channel: CHANNEL_PLANS_REMINDERS,
            title: title.clone(),
            body: t_args(
                locale,
                |m| m.notifications.push_reminder_recurring,
                &[("title", &rule.title)],
            ),
            target_screen: "money",
            item_id: rule.id.to_string(),
        });
    }

    for loan in loans {
        if loan.status != LoanStatus::Active {
            continue;
        }
        let Some(due_date) = loan.due_date else {
            continue;
        };
        let Some(trigger_ms) = local_epoch_ms(due_date, default_morning) else {
            continue;
        };
        if trigger_ms <= now_ms {
            continue;
        }
        out.push(ScheduledReminderPayload {
            id: stable_reminder_id(b"loan", loan.id),
            trigger_at_epoch_ms: trigger_ms,
            channel: CHANNEL_PLANS_REMINDERS,
            title: title.clone(),
            body: t_args(
                locale,
                |m| m.notifications.push_reminder_loan,
                &[("counterparty", &loan.counterparty_name)],
            ),
            target_screen: "money",
            item_id: loan.id.to_string(),
        });
    }

    out.sort_by_key(|item| item.trigger_at_epoch_ms);
    out.truncate(MAX_SCHEDULED_REMINDERS);
    out
}

impl RootView {
    #[cfg_attr(
        not(all(target_os = "android", feature = "native")),
        allow(unused_variables)
    )]
    pub(crate) fn sync_android_notifications_after_auth(&mut self, cx: &mut Context<Self>) {
        self.state.android_notifications_permitted = has_notification_permission();

        #[cfg(all(target_os = "android", feature = "native"))]
        {
            if !self.state.android_push_permission_prompted
                && self.state.notification_prefs.phone_notifications_enabled
                && !self.state.android_notifications_permitted
            {
                self.state.android_push_permission_prompted = true;
                if let Some(ref db_arc) = self.db
                    && let Ok(locked) = db_arc.lock()
                {
                    self.state.save_settings_to_db(&locked);
                }
                if let Err(err) = request_notification_permission() {
                    warn!("Unable to prompt Android notification permission: {err}");
                }
            }

            if self.state.notification_prefs.phone_notifications_enabled {
                if let Err(err) = fetch_android_fcm_token() {
                    warn!("Unable to request Android FCM token: {err}");
                }
                if self.state.android_fcm_token.is_some() {
                    self.sync_android_fcm_token_to_server(cx);
                }
            }
        }

        self.sync_android_local_reminders();
        self.apply_pending_notification_deep_link(cx);
    }

    #[cfg_attr(not(all(target_os = "android", feature = "native")), allow(dead_code))]
    pub(crate) fn handle_android_notification_signal(
        &mut self,
        signal: AndroidNotificationSignal,
        cx: &mut Context<Self>,
    ) {
        match signal {
            AndroidNotificationSignal::FcmToken(token) => {
                self.state.android_fcm_token = Some(token);
                if self.state.is_authenticated
                    && self.state.notification_prefs.phone_notifications_enabled
                {
                    self.sync_android_fcm_token_to_server(cx);
                }
            }
            AndroidNotificationSignal::PermissionResult(granted) => {
                self.state.android_notifications_permitted = granted;
                let locale = self.state.locale;
                let toast_key = if granted {
                    "notifications_settings.permission_granted_toast"
                } else {
                    "notifications_settings.permission_denied_toast"
                };
                self.state.set_toast(t_dyn(locale, toast_key), !granted);
                if granted && self.state.is_authenticated {
                    if let Err(err) = fetch_android_fcm_token() {
                        #[cfg(all(target_os = "android", feature = "native"))]
                        warn!("Unable to fetch Android FCM token after grant: {err}");
                        #[cfg(not(all(target_os = "android", feature = "native")))]
                        let _ = err;
                    }
                    self.sync_android_local_reminders();
                }
                cx.notify();
            }
            AndroidNotificationSignal::TapDeepLink {
                target_screen,
                item_id,
            } => {
                self.state.pending_notification_deep_link = Some((target_screen, item_id));
                self.apply_pending_notification_deep_link(cx);
            }
        }
    }

    pub(crate) fn sync_android_fcm_token_to_server(&mut self, cx: &mut Context<Self>) {
        #[cfg(all(target_os = "android", feature = "native"))]
        {
            if !self.state.is_authenticated
                || self.state.auth_token.is_none()
                || !self.state.notification_prefs.phone_notifications_enabled
            {
                return;
            }
            let Some(token) = self
                .state
                .android_fcm_token
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
            else {
                return;
            };
            let req = RegisterPushTokenRequest {
                platform: "android".to_string(),
                token,
                locale: Some(self.state.locale.as_str().to_string()),
                hide_balances_on_lock_screen: self
                    .state
                    .notification_prefs
                    .hide_balances_on_lock_screen,
            };
            let client = self.api.client.clone();
            let fut = self
                .api
                .run(async move { client.register_push_token(&req).await });
            cx.spawn(async move |_, _| {
                if let Err(err) = fut.await {
                    warn!("Failed to register Android FCM token with server: {err}");
                }
            })
            .detach();
        }
        #[cfg(not(all(target_os = "android", feature = "native")))]
        let _ = cx;
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn take_android_fcm_token_and_cancel_alarms(&mut self) -> Option<String> {
        let _ = cancel_all_android_reminders();
        self.state.android_fcm_token.take()
    }

    pub fn unregister_android_fcm_token(&mut self, cx: &mut Context<Self>) {
        let token = self.take_android_fcm_token_and_cancel_alarms();
        #[cfg(all(target_os = "android", feature = "native"))]
        if self.state.is_authenticated && self.state.auth_token.is_some() {
            let client = self.api.client.clone();
            let fut = self.api.run(async move {
                if let Err(err) = client.delete_push_token(token.as_deref()).await {
                    warn!("Failed to delete Android FCM token on server: {err}");
                }
            });
            cx.spawn(async move |_, _| {
                fut.await;
            })
            .detach();
        }
        #[cfg(not(all(target_os = "android", feature = "native")))]
        let _ = (token, cx);
    }

    pub fn sync_android_local_reminders(&mut self) {
        #[cfg(all(target_os = "android", feature = "native"))]
        {
            if !self.state.is_authenticated {
                let _ = cancel_all_android_reminders();
                return;
            }
            let reminders = collect_scheduled_reminders(
                &self.state.projects,
                &self.state.recurring_rules,
                &self.state.loans,
                &self.state.notification_prefs,
                self.state.locale,
                Utc::now(),
            );
            if reminders.is_empty() {
                if let Err(err) = cancel_all_android_reminders() {
                    warn!("Failed to clear Android local reminders: {err}");
                }
                return;
            }
            match serde_json::to_string(&reminders) {
                Ok(json) => {
                    if let Err(err) = sync_android_reminders_json(&json) {
                        warn!("Failed to sync Android local reminders: {err}");
                    }
                }
                Err(err) => {
                    warn!("Failed to serialize Android local reminders: {err}");
                }
            }
        }
    }

    pub fn request_android_notification_permission(&mut self, cx: &mut Context<Self>) {
        self.state.android_push_permission_prompted = true;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db_arc) = self.db
            && let Ok(locked) = db_arc.lock()
        {
            self.state.save_settings_to_db(&locked);
        }
        let _ = request_notification_permission();
        self.state.android_notifications_permitted = has_notification_permission();
        cx.notify();
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn apply_pending_notification_deep_link(&mut self, cx: &mut Context<Self>) {
        if self.state.pending_notification_deep_link.is_none() {
            self.state.pending_notification_deep_link = consume_launch_deep_link();
        }
        if !self.state.is_authenticated {
            return;
        }

        let Some((target, item_id)) = self.state.pending_notification_deep_link.take() else {
            return;
        };

        let screen = parse_notification_target(&target);
        let mut selected_recurring_rule_id = None;
        if screen == Screen::Transactions
            && let Some(ref raw_id) = item_id
            && let Ok(uuid) = uuid::Uuid::parse_str(raw_id)
        {
            if self.state.loans.iter().any(|l| l.id == uuid) {
                self.state.money_tab = MoneyTab::Commit;
                self.state.commit_sub_tab = CommitSubTab::Loans;
            } else if self.state.recurring_rules.iter().any(|r| r.id == uuid) {
                self.state.money_tab = MoneyTab::Commit;
                self.state.commit_sub_tab = CommitSubTab::Recurring;
                selected_recurring_rule_id = Some(uuid);
            }
        }

        self.select_screen(screen, cx);
        if let Some(rule_id) = selected_recurring_rule_id {
            self.state.selected_recurring_rule_id = Some(rule_id);
            self.state.recurring_detail_return_screen = Some(Screen::Transactions);
            cx.notify();
        }
        self.refresh_active_scope(cx);
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use rust_decimal::Decimal;
    use umuryango_core_domain::models::{
        LoanDirection, ProjectStatus, RecurringFrequency, TransactionType,
    };
    use umuryango_core_domain::scope::LedgerScope;
    use uuid::Uuid;

    use super::*;

    fn sample_scope() -> LedgerScope {
        LedgerScope::Family {
            family_id: Uuid::new_v4(),
        }
    }

    #[test]
    fn parses_deep_link_targets_into_screens() {
        assert_eq!(parse_notification_target("projects"), Screen::Projects);
        assert_eq!(parse_notification_target("MONEY"), Screen::Transactions);
        assert_eq!(
            parse_notification_target("notifications"),
            Screen::Notifications
        );
        assert_eq!(parse_notification_target("unknown"), Screen::Notifications);
    }

    #[test]
    fn parses_launch_notification_tap_json_payload() {
        assert_eq!(parse_notification_tap_json(""), None);
        assert_eq!(
            parse_notification_tap_json(r#"{"target_screen":"projects","item_id":"abc-123"}"#),
            Some(("projects".to_string(), Some("abc-123".to_string())))
        );
        assert_eq!(
            parse_notification_tap_json(r#"{"target_screen":"notifications"}"#),
            Some(("notifications".to_string(), None))
        );
    }

    #[test]
    fn collects_future_reminders_and_skips_completed_or_disabled() {
        let now = Utc::now();
        let future_date = (now + Duration::days(3)).date_naive();
        let past_date = (now - Duration::days(2)).date_naive();
        let scope = sample_scope();
        let user_id = Uuid::new_v4();

        let projects = vec![
            Project {
                id: Uuid::new_v4(),
                scope,
                name: "School Fees Task".to_string(),
                description: None,
                item_kind: ProjectItemKind::Task,
                connect_to_savings: false,
                linked_wallet_id: None,
                assigned_to: None,
                is_completed: false,
                target_amount: Decimal::ZERO,
                allocated_amount: Decimal::ZERO,
                status: ProjectStatus::Planning,
                start_date: None,
                target_end_date: Some(future_date),
                target_time: Some("14:30".to_string()),
                created_by: user_id,
                created_at: now,
                updated_at: now,
            },
            Project {
                id: Uuid::new_v4(),
                scope,
                name: "Already Done Event".to_string(),
                description: None,
                item_kind: ProjectItemKind::Event,
                connect_to_savings: false,
                linked_wallet_id: None,
                assigned_to: None,
                is_completed: true,
                target_amount: Decimal::ZERO,
                allocated_amount: Decimal::ZERO,
                status: ProjectStatus::Completed,
                start_date: None,
                target_end_date: Some(future_date),
                target_time: None,
                created_by: user_id,
                created_at: now,
                updated_at: now,
            },
        ];

        let recurring = vec![RecurringRule {
            id: Uuid::new_v4(),
            scope,
            tx_type: TransactionType::Expense,
            title: "House Rent".to_string(),
            amount: Decimal::from(250_000),
            frequency: RecurringFrequency::Monthly,
            next_due_date: future_date,
            wallet_id: None,
            recipient_member_id: None,
            recipient_name: None,
            recipient_wallet_id: None,
            recipient_wallet_name: None,
            category: "Housing".to_string(),
            linked_loan_id: None,
            linked_project_id: None,
            is_active: true,
            created_at: now,
            updated_at: now,
        }];

        let loans = vec![
            Loan {
                id: Uuid::new_v4(),
                scope,
                counterparty_name: "Uncle Jean".to_string(),
                principal_amount: Decimal::from(100_000),
                balance_remaining: Decimal::from(50_000),
                interest_rate: Decimal::ZERO,
                due_date: Some(future_date),
                direction: LoanDirection::Lent,
                status: LoanStatus::Active,
                notes: None,
                created_at: now,
                updated_at: now,
            },
            Loan {
                id: Uuid::new_v4(),
                scope,
                counterparty_name: "Overdue Sample".to_string(),
                principal_amount: Decimal::from(10_000),
                balance_remaining: Decimal::from(10_000),
                interest_rate: Decimal::ZERO,
                due_date: Some(past_date),
                direction: LoanDirection::Borrowed,
                status: LoanStatus::Active,
                notes: None,
                created_at: now,
                updated_at: now,
            },
        ];

        let enabled_prefs = NotificationPreferences::default();
        let collected = collect_scheduled_reminders(
            &projects,
            &recurring,
            &loans,
            &enabled_prefs,
            Locale::En,
            now,
        );
        assert_eq!(collected.len(), 3);
        assert!(collected.iter().all(|item| item.id > 0));
        assert!(
            collected
                .iter()
                .any(|item| item.target_screen == "projects")
        );
        assert!(
            collected
                .iter()
                .any(|item| item.body.contains("House Rent"))
        );
        assert!(
            collected
                .iter()
                .any(|item| item.body.contains("Uncle Jean"))
        );

        let disabled_prefs = NotificationPreferences {
            reminders_enabled: false,
            ..Default::default()
        };
        assert!(
            collect_scheduled_reminders(
                &projects,
                &recurring,
                &loans,
                &disabled_prefs,
                Locale::En,
                now,
            )
            .is_empty()
        );
    }
}
