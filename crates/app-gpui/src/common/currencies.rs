//! Currency catalog and exact `Decimal` conversion/formatting helpers (default: RWF).

use std::collections::HashMap;
use std::str::FromStr;

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::TransactionType;

use crate::screens::dashboard::formatters::{
    format_compact_rwf_precise, format_grouped_i128, format_rwf, format_signed_grouped,
    format_signed_rwf,
};

pub use super::currencies_catalog::CURRENCIES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyOption {
    pub code: &'static str,
    pub symbol: &'static str,
    pub name: &'static str,
    pub decimals: u32,
    pub country_iso: &'static str,
    pub countries: &'static str,
}

pub fn find_currency(code: &str) -> Option<&'static CurrencyOption> {
    CURRENCIES
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(code))
}

pub fn currency_for_country_iso(iso: &str) -> &'static str {
    let upper = iso.trim().to_ascii_uppercase();
    if let Some(opt) = CURRENCIES.iter().find(|c| c.country_iso == upper) {
        return opt.code;
    }
    match upper.as_str() {
        "FR" | "DE" | "NL" | "IT" | "ES" | "PT" | "AT" | "IE" | "FI" | "GR" | "CY" | "EE"
        | "LV" | "LT" | "LU" | "MT" | "SK" | "SI" | "HR" | "AD" | "MC" | "ME" | "XK" => "EUR",
        "CI" | "BF" | "BJ" | "ML" | "NE" | "TG" | "GW" => "XOF",
        "CG" | "GA" | "TD" | "CF" | "GQ" => "XAF",
        _ => "RWF",
    }
}

/// Parses an Open Exchange Rates / ExchangeRate-API JSON payload (`base_code: "USD"`)
/// into exact `Decimal` values keyed by uppercase ISO-4217 currency code.
pub fn parse_usd_rates_payload(
    body: &serde_json::Value,
) -> Result<(HashMap<String, Decimal>, Option<String>), String> {
    let rates_obj = body
        .get("rates")
        .and_then(|r| r.as_object())
        .ok_or_else(|| "Missing rates object in exchange rate response".to_string())?;

    let mut map = HashMap::with_capacity(rates_obj.len() + 1);
    map.insert("USD".to_string(), Decimal::ONE);

    for (code, raw_val) in rates_obj {
        let val_str = if let Some(s) = raw_val.as_str() {
            s.trim().to_string()
        } else {
            raw_val.to_string()
        };
        if let Ok(dec) = Decimal::from_str(val_str.trim())
            && dec > Decimal::ZERO
        {
            map.insert(code.trim().to_ascii_uppercase(), dec);
        }
    }

    if !map.contains_key("RWF") {
        return Err("Missing RWF rate in USD exchange rate payload".to_string());
    }

    let updated = body
        .get("time_last_update_utc")
        .and_then(|v| v.as_str())
        .map(ToOwned::to_owned);

    Ok((map, updated))
}

/// Computes `1 RWF -> target_code` conversion factor from a `1 USD -> X` rate table.
pub fn rate_from_rwf_via_usd(
    target_code: &str,
    usd_rates: &HashMap<String, Decimal>,
) -> Option<Decimal> {
    let upper = target_code.trim().to_ascii_uppercase();
    if upper == "RWF" {
        return Some(Decimal::ONE);
    }
    let usd_to_rwf = *usd_rates.get("RWF")?;
    if usd_to_rwf <= Decimal::ZERO {
        return None;
    }
    let usd_to_target = if upper == "USD" {
        Decimal::ONE
    } else {
        *usd_rates.get(&upper)?
    };
    if usd_to_target <= Decimal::ZERO {
        return None;
    }
    Some(usd_to_target / usd_to_rwf)
}

/// Formats `1$ = <amount> <Currency Name>` using exact `Decimal` fixed-point math
/// (e.g. `"1$ = 1,475.11 Rwandan Franc"`, `"1$ = 0.93 Euro"`, `"1$ = 1.00 US Dollar"`).
pub fn format_usd_benchmark_line(
    opt: &CurrencyOption,
    usd_rates: &HashMap<String, Decimal>,
) -> Option<String> {
    let rate = if opt.code == "USD" {
        Decimal::ONE
    } else {
        *usd_rates.get(opt.code)?
    };
    if rate <= Decimal::ZERO {
        return None;
    }
    let decimals = if opt.decimals == 3 || rate < Decimal::new(10, 2) {
        4.min(opt.decimals.max(3))
    } else {
        2
    };
    let formatted = format_decimal_grouped_places(rate, decimals);
    Some(format!("1$ = {} {}", formatted, opt.name))
}

pub fn convert_from_rwf(amount_rwf: Decimal, code: &str, rate_from_rwf: Decimal) -> Decimal {
    if code.eq_ignore_ascii_case("RWF") || rate_from_rwf <= Decimal::ZERO {
        amount_rwf
    } else {
        amount_rwf * rate_from_rwf
    }
}

pub fn format_decimal_grouped_places(val: Decimal, decimals: u32) -> String {
    if decimals == 0 {
        return format_grouped_i128(val.round().to_i128().unwrap_or(0));
    }
    let factor: i128 = 10_i128.pow(decimals);
    let scale = Decimal::from(factor);
    let scaled = (val * scale).round().to_i128().unwrap_or(0);
    let sign = if scaled < 0 { "-" } else { "" };
    let abs_scaled = scaled.unsigned_abs();
    let ufactor = factor as u128;
    let whole = (abs_scaled / ufactor) as i128;
    let frac = abs_scaled % ufactor;
    let width = decimals as usize;
    format!("{sign}{}.{frac:0width$}", format_grouped_i128(whole))
}

pub fn format_display_money(amount_rwf: Decimal, code: &str, rate_from_rwf: Decimal) -> String {
    if code.eq_ignore_ascii_case("RWF") {
        return format_rwf(amount_rwf);
    }
    let opt = find_currency(code);
    let decimals = opt.map(|c| c.decimals).unwrap_or(2);
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    format!(
        "{} {}",
        format_decimal_grouped_places(converted, decimals),
        code
    )
}

pub fn format_display_grouped_only(
    amount_rwf: Decimal,
    code: &str,
    rate_from_rwf: Decimal,
) -> String {
    let decimals = if code.eq_ignore_ascii_case("RWF") {
        0
    } else {
        find_currency(code).map(|c| c.decimals).unwrap_or(2)
    };
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    format_decimal_grouped_places(converted, decimals)
}

pub fn format_display_signed_grouped(
    amount_rwf: Decimal,
    code: &str,
    rate_from_rwf: Decimal,
) -> String {
    if code.eq_ignore_ascii_case("RWF") {
        return format_signed_grouped(amount_rwf);
    }
    let decimals = find_currency(code).map(|c| c.decimals).unwrap_or(2);
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    let formatted = format_decimal_grouped_places(converted, decimals);
    if converted > Decimal::ZERO && !formatted.starts_with('-') {
        format!("+{formatted}")
    } else {
        formatted
    }
}

pub fn format_display_signed_money(
    tx_type: TransactionType,
    amount_rwf: Decimal,
    code: &str,
    rate_from_rwf: Decimal,
) -> String {
    if code.eq_ignore_ascii_case("RWF") {
        return format_signed_rwf(tx_type, amount_rwf);
    }
    let decimals = find_currency(code).map(|c| c.decimals).unwrap_or(2);
    let converted = convert_from_rwf(amount_rwf.abs(), code, rate_from_rwf);
    let grouped = format_decimal_grouped_places(converted, decimals);
    match tx_type {
        TransactionType::Income => format!("+{grouped} {code}"),
        TransactionType::Expense => format!("-{grouped} {code}"),
        TransactionType::Handover => format!("{grouped} {code}"),
    }
}

pub fn format_display_compact(amount_rwf: Decimal, code: &str, rate_from_rwf: Decimal) -> String {
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    if code.eq_ignore_ascii_case("RWF") {
        format_compact_rwf_precise(converted)
    } else {
        format_decimal_grouped_places(
            converted,
            find_currency(code).map(|c| c.decimals).unwrap_or(2),
        )
    }
}

pub fn format_display_compact_short(
    amount_rwf: Decimal,
    code: &str,
    rate_from_rwf: Decimal,
) -> String {
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    let decimals = find_currency(code).map(|c| c.decimals).unwrap_or(0);
    if decimals == 0 {
        crate::screens::dashboard::formatters::format_compact_short(converted)
    } else {
        format_decimal_grouped_places(converted, decimals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets_flags::COUNTRY_FLAG_ASSETS;

    #[test]
    fn every_currency_has_an_embedded_country_flag_and_unique_code() {
        assert!(CURRENCIES.len() >= 150);
        let mut seen = std::collections::HashSet::new();
        for opt in CURRENCIES {
            assert!(
                seen.insert(opt.code),
                "Duplicate currency code in catalog: {}",
                opt.code
            );
            let expected_path = format!(
                "crates/app-gpui/assets/flags/countries/{}.svg",
                opt.country_iso
            );
            assert!(
                COUNTRY_FLAG_ASSETS.iter().any(|(p, _)| *p == expected_path),
                "Missing embedded flag asset for {} ({})",
                opt.code,
                expected_path
            );
        }
    }

    #[test]
    fn parses_live_usd_payload_and_formats_benchmark_lines() {
        let sample = serde_json::json!({
            "result": "success",
            "base_code": "USD",
            "time_last_update_utc": "Sun, 27 Dec 2026 00:02:31 +0000",
            "rates": {
                "USD": 1,
                "RWF": 1475.11,
                "EUR": 0.9344,
                "KES": 129.964,
                "KWD": 0.3117
            }
        });
        let (rates, updated) = parse_usd_rates_payload(&sample).expect("valid USD payload");
        assert_eq!(
            updated.as_deref(),
            Some("Sun, 27 Dec 2026 00:02:31 +0000")
        );

        let rwf = find_currency("RWF").unwrap();
        assert_eq!(
            format_usd_benchmark_line(rwf, &rates).as_deref(),
            Some("1$ = 1,475.11 Rwandan Franc")
        );

        let usd = find_currency("USD").unwrap();
        assert_eq!(
            format_usd_benchmark_line(usd, &rates).as_deref(),
            Some("1$ = 1.00 US Dollar")
        );

        let eur = find_currency("EUR").unwrap();
        assert_eq!(
            format_usd_benchmark_line(eur, &rates).as_deref(),
            Some("1$ = 0.93 Euro")
        );

        let kwd = find_currency("KWD").unwrap();
        assert_eq!(
            format_usd_benchmark_line(kwd, &rates).as_deref(),
            Some("1$ = 0.312 Kuwaiti Dinar")
        );

        let rwf_to_usd = rate_from_rwf_via_usd("USD", &rates).unwrap();
        let converted = convert_from_rwf(Decimal::new(147_511, 2), "USD", rwf_to_usd);
        assert_eq!(format_decimal_grouped_places(converted, 2), "1.00");
    }
}
