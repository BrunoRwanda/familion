//! Read-only member and wallet lookup helpers on `AppState`.

use umuryango_core_domain::SyncStatus;
use umuryango_core_domain::models::Wallet;
use uuid::Uuid;

use crate::state::AppState;

impl AppState {
    /// Returns `true` when the device currently has no internet access for live FX rates.
    pub fn is_currency_offline(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if !crate::web_platform::is_browser_online() {
            return true;
        }
        self.sync_status == SyncStatus::Offline || self.currency_rate_offline
    }

    /// Resolves the custodian display name for a wallet from real PostgreSQL metadata.
    pub fn custodian_name_for_wallet(&self, wallet: &Wallet) -> Option<String> {
        if let Some(name) = self.wallet_custodian_names.get(&wallet.id) {
            return Some(name.clone());
        }
        if let Some(cid) = wallet.custodian_id {
            return self.actor_name(cid);
        }
        None
    }

    /// Resolves a wallet ID to its display name in the active scope.
    pub fn wallet_name(&self, wallet_id: Uuid) -> String {
        self.wallets
            .iter()
            .find(|w| w.id == wallet_id)
            .map(|w| w.name.clone())
            .unwrap_or_else(|| "\u{2014}".to_string())
    }

    /// Resolves a user ID to a real member name (or current user's name).
    pub fn actor_name(&self, user_id: Uuid) -> Option<String> {
        if user_id == self.user_id && !self.user_name.is_empty() {
            return Some(self.user_name.clone());
        }
        self.family_members
            .iter()
            .find(|m| m.user_id == user_id)
            .map(|m| {
                m.display_name
                    .clone()
                    .unwrap_or_else(|| m.full_name.clone())
            })
    }

    /// Resolves an acting member's avatar URL from current profile or cached family member lists.
    pub fn resolve_actor_avatar(&self, actor_name: &str) -> Option<&str> {
        let needle = actor_name.trim();
        if needle.is_empty() {
            return None;
        }
        if !self.user_name.trim().is_empty()
            && self.user_name.trim().eq_ignore_ascii_case(needle)
            && let Some(url) = self
                .user_avatar_url
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            return Some(url);
        }
        for member in self
            .family_members
            .iter()
            .chain(self.settings_family_members.iter())
        {
            let matches_full = member.full_name.trim().eq_ignore_ascii_case(needle);
            let matches_display = member
                .display_name
                .as_deref()
                .map(str::trim)
                .is_some_and(|d| d.eq_ignore_ascii_case(needle));
            if (matches_full || matches_display)
                && let Some(url) = member
                    .avatar_url
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            {
                return Some(url);
            }
        }
        None
    }
}
