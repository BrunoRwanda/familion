//! Live global `$1 USD` exchange-rate synchronization and internet-gated display currency switching.

use std::collections::HashMap;

use gpui_kit::Context;
use rust_decimal::Decimal;
#[cfg(not(target_arch = "wasm32"))]
use umuryango_core_domain::SyncStatus;

use crate::RootView;
use crate::common::currencies::{parse_usd_rates_payload, rate_from_rwf_via_usd};

const LIVE_USD_FX_URL: &str = "https://open.er-api.com/v6/latest/USD";

#[cfg(target_arch = "wasm32")]
const WEB_STORAGE_DISPLAY_CURRENCY: &str = "familion.display_currency";
#[cfg(target_arch = "wasm32")]
const WEB_STORAGE_USD_RATES: &str = "familion.currency_usd_rates";
#[cfg(target_arch = "wasm32")]
const WEB_STORAGE_FX_UPDATED: &str = "familion.currency_updated_at";

impl RootView {
    /// Restores cached USD exchange rates and display currency on WebAssembly startup,
    /// then probes live internet access and `$1` rates in the background.
    pub fn init_currency_rates(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_arch = "wasm32")]
        {
            use umuryango_core_domain::platform::PlatformStorage;
            let storage = crate::web_platform::WebStorage::new();
            if let Some(raw_rates) = storage.get(WEB_STORAGE_USD_RATES)
                && let Ok(parsed) = serde_json::from_str::<HashMap<String, Decimal>>(&raw_rates)
                && !parsed.is_empty()
            {
                self.state.currency_usd_rates = parsed;
            }
            if let Some(updated) = storage.get(WEB_STORAGE_FX_UPDATED)
                && !updated.trim().is_empty()
            {
                self.state.currency_rate_updated_at = Some(updated);
            }
            if let Some(saved_code) = storage.get(WEB_STORAGE_DISPLAY_CURRENCY) {
                let upper = saved_code.trim().to_ascii_uppercase();
                if !upper.is_empty() {
                    self.state.display_currency = upper;
                }
            }
            if let Some(derived) =
                rate_from_rwf_via_usd(&self.state.display_currency, &self.state.currency_usd_rates)
            {
                self.state.currency_rate_from_rwf = derived;
            }
        }
        self.refresh_currency_rates_internal(None, false, cx);
    }

    /// Refreshes all global `1$ -> Currency` rates in a single request so every country row
    /// shows live real exchange rates simultaneously without clicking.
    pub fn refresh_currency_rates(&mut self, show_error_toast: bool, cx: &mut Context<Self>) {
        self.refresh_currency_rates_internal(None, show_error_toast, cx);
    }

    /// Switches the active display currency ONLY when live internet connectivity is available.
    /// Offline currency changes are blocked so stale/missing exchange rates are never applied.
    pub fn set_display_currency(&mut self, target_code: &str, cx: &mut Context<Self>) {
        let code = target_code.trim().to_ascii_uppercase();
        if code.is_empty() {
            return;
        }
        let locale = self.state.locale;

        if self.state.is_currency_offline() {
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
                true,
            );
            cx.notify();
            return;
        }

        if code == "RWF" {
            self.state.display_currency = "RWF".to_string();
            self.state.currency_rate_from_rwf = Decimal::ONE;
            self.persist_currency_preferences();
            cx.notify();
            return;
        }

        if let Some(derived) = rate_from_rwf_via_usd(&code, &self.state.currency_usd_rates) {
            self.state.display_currency = code;
            self.state.currency_rate_from_rwf = derived;
            self.persist_currency_preferences();
            cx.notify();
            return;
        }

        self.refresh_currency_rates_internal(Some(code), true, cx);
    }

    fn persist_currency_preferences(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db) = self.db
            && let Ok(locked) = db.lock()
        {
            self.state.save_settings_to_db(&locked);
        }

        #[cfg(target_arch = "wasm32")]
        {
            use umuryango_core_domain::platform::PlatformStorage;
            let mut storage = crate::web_platform::WebStorage::new();
            let _ = storage.set(WEB_STORAGE_DISPLAY_CURRENCY, &self.state.display_currency);
            if !self.state.currency_usd_rates.is_empty()
                && let Ok(json) = serde_json::to_string(&self.state.currency_usd_rates)
            {
                let _ = storage.set(WEB_STORAGE_USD_RATES, &json);
            }
            if let Some(ref updated) = self.state.currency_rate_updated_at {
                let _ = storage.set(WEB_STORAGE_FX_UPDATED, updated);
            }
        }
    }

    fn apply_fetched_usd_rates(
        &mut self,
        rates: HashMap<String, Decimal>,
        updated: Option<String>,
        pending_target: Option<String>,
    ) {
        self.state.currency_rate_offline = false;
        #[cfg(not(target_arch = "wasm32"))]
        if self.state.sync_status == SyncStatus::Offline {
            self.state.sync_status = SyncStatus::Synced;
        }
        self.state.currency_usd_rates = rates;
        if updated.is_some() {
            self.state.currency_rate_updated_at = updated;
        }
        if let Some(target) = pending_target {
            if let Some(derived) = rate_from_rwf_via_usd(&target, &self.state.currency_usd_rates) {
                self.state.display_currency = target;
                self.state.currency_rate_from_rwf = derived;
            }
        } else if let Some(derived) =
            rate_from_rwf_via_usd(&self.state.display_currency, &self.state.currency_usd_rates)
        {
            self.state.currency_rate_from_rwf = derived;
        }
        self.persist_currency_preferences();
    }

    fn refresh_currency_rates_internal(
        &mut self,
        pending_target: Option<String>,
        show_error_toast: bool,
        cx: &mut Context<Self>,
    ) {
        if self.state.currency_rate_loading && pending_target.is_none() {
            return;
        }
        let locale = self.state.locale;

        #[cfg(target_arch = "wasm32")]
        if !crate::web_platform::is_browser_online() {
            self.state.currency_rate_loading = false;
            self.state.currency_rate_offline = true;
            if show_error_toast {
                self.state.set_toast(
                    umuryango_i18n::t(locale, |m| m.errors.network_offline),
                    true,
                );
            }
            cx.notify();
            return;
        }

        self.state.currency_rate_loading = true;
        cx.notify();

        #[cfg(not(target_arch = "wasm32"))]
        {
            let fut = self.api.run(async move {
                let resp = reqwest::get(LIVE_USD_FX_URL)
                    .await
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status()));
                }
                let body: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
                parse_usd_rates_payload(&body)
            });

            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.currency_rate_loading = false;
                    match res {
                        Ok((rates, updated)) => {
                            this.apply_fetched_usd_rates(rates, updated, pending_target);
                        }
                        Err(_) => {
                            this.state.currency_rate_offline = true;
                            if show_error_toast {
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.errors.network_offline),
                                    true,
                                );
                            }
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }

        #[cfg(target_arch = "wasm32")]
        {
            cx.spawn(async move |this, cx| {
                let res = crate::web_platform::web_fetch_json::<serde_json::Value>(
                    "GET",
                    LIVE_USD_FX_URL,
                    None,
                    None,
                    locale,
                )
                .await
                .map_err(|(_, msg)| msg)
                .and_then(|body| parse_usd_rates_payload(&body));

                let _ = this.update(cx, |this, cx| {
                    this.state.currency_rate_loading = false;
                    match res {
                        Ok((rates, updated)) => {
                            this.apply_fetched_usd_rates(rates, updated, pending_target);
                        }
                        Err(_) => {
                            this.state.currency_rate_offline = true;
                            if show_error_toast {
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.errors.network_offline),
                                    true,
                                );
                            }
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }
}
