pub mod error_catalog;
pub mod keys;
pub mod loader;

pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated_keys.rs"));
}

pub use error_catalog::{LocalizableError, LocalizedError, localize_domain_error};
pub use generated::{MESSAGES, Messages};
pub use keys::{Locale, terms};
pub use loader::{EN_JSON, RW_JSON, lookup_and_format, reload_bundle};

/// Compile-time checked dot-path localization function.
///
/// Example: `t(locale, |m| m.settings.current_password_required)`
pub fn t(locale: Locale, key: impl FnOnce(&Messages) -> &'static str) -> String {
    lookup_and_format(locale, key(&MESSAGES), &[])
}

/// Compile-time checked dot-path localization function with dynamic arguments.
///
/// Example: `t_args(locale, |m| m.notifications.income_added, &[("actor", "Alice")])`
pub fn t_args(
    locale: Locale,
    key: impl FnOnce(&Messages) -> &'static str,
    args: &[(&str, &str)],
) -> String {
    lookup_and_format(locale, key(&MESSAGES), args)
}

/// Dynamic runtime key lookup for computed keys (e.g. `format!("auth.month_{m}")`).
pub fn t_dyn(locale: Locale, key: &str) -> String {
    lookup_and_format(locale, key, &[])
}

/// Dynamic runtime key lookup with interpolation arguments.
pub fn t_dyn_args(locale: Locale, key: &str, args: &[(&str, &str)]) -> String {
    lookup_and_format(locale, key, args)
}

#[derive(Debug, Clone, Default)]
pub struct Localizer;

impl Localizer {
    pub fn new() -> Self {
        Self
    }

    pub fn translate(&self, locale: Locale, key: &str, args: Option<&[(&str, &str)]>) -> String {
        lookup_and_format(locale, key, args.unwrap_or(&[]))
    }
}

pub struct Translator;

impl Translator {
    /// Compile-time checked localization for the specified locale and key selector.
    pub fn t(
        locale: Locale,
        key: impl FnOnce(&Messages) -> &'static str,
        args: Option<&[(&str, &str)]>,
    ) -> String {
        lookup_and_format(locale, key(&MESSAGES), args.unwrap_or(&[]))
    }

    /// Dynamic runtime key localization for the specified locale and key string.
    pub fn t_dyn(locale: Locale, key: &str, args: Option<&[(&str, &str)]>) -> String {
        lookup_and_format(locale, key, args.unwrap_or(&[]))
    }

    /// Formats error code to human-readable message in requested locale
    pub fn localize_error(
        locale: Locale,
        error_code: &str,
        args: Option<&[(&str, &str)]>,
    ) -> String {
        let key = if error_code.starts_with("errors.") {
            error_code.to_string()
        } else if error_code.starts_with("error-") {
            format!(
                "errors.{}",
                error_code.trim_start_matches("error-").replace('-', "_")
            )
        } else {
            format!("errors.{}", error_code.replace('-', "_").to_lowercase())
        };
        lookup_and_format(locale, &key, args.unwrap_or(&[]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_translation_lookup() {
        assert_eq!(t(Locale::En, |m| m.common.app_name), "Familion");
        assert_eq!(t(Locale::Rw, |m| m.common.app_name), "Familion");

        assert_eq!(t(Locale::En, |m| m.common.save), "Save");
        assert_eq!(t(Locale::Rw, |m| m.common.save), "Bika");
    }

    #[test]
    fn test_interpolation() {
        let en_notif = t_args(
            Locale::En,
            |m| m.notifications.income_added,
            &[
                ("actor", "Alice"),
                ("amount", "25,000"),
                ("wallet", "MoMo"),
                ("source", "Salary"),
            ],
        );
        assert_eq!(en_notif, "Alice added 25,000 RWF to MoMo (Salary).");

        let rw_notif = t_args(
            Locale::Rw,
            |m| m.notifications.income_added,
            &[
                ("actor", "Alice"),
                ("amount", "25,000"),
                ("wallet", "MoMo"),
                ("source", "Salary"),
            ],
        );
        assert_eq!(
            rw_notif,
            "Alice yongeye 25,000 RWF kuri konti 'MoMo' (Salary)."
        );
    }

    #[test]
    fn test_fallback_to_english() {
        assert_eq!(t_dyn(Locale::Rw, "nonexistent.key.xyz"), "nonexistent.key.xyz");
    }

    #[test]
    fn test_legacy_key_canonicalization() {
        assert_eq!(t_dyn(Locale::En, "app-name"), "Familion");
    }
}
