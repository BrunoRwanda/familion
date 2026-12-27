//! Currency catalog and exact `Decimal` conversion/formatting helpers (default: RWF).

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::TransactionType;

use crate::screens::dashboard::formatters::{
    format_compact_rwf_precise, format_grouped_i128, format_rwf, format_signed_grouped,
    format_signed_rwf,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyOption {
    pub code: &'static str,
    pub symbol: &'static str,
    pub name: &'static str,
    pub decimals: u32,
    pub country_iso: &'static str,
}

pub const CURRENCIES: &[CurrencyOption] = &[
    CurrencyOption {
        code: "RWF",
        symbol: "RWF",
        name: "Rwandan Franc",
        decimals: 0,
        country_iso: "RW",
    },
    CurrencyOption {
        code: "USD",
        symbol: "$",
        name: "US Dollar",
        decimals: 2,
        country_iso: "US",
    },
    CurrencyOption {
        code: "EUR",
        symbol: "€",
        name: "Euro",
        decimals: 2,
        country_iso: "BE",
    },
    CurrencyOption {
        code: "GBP",
        symbol: "£",
        name: "British Pound",
        decimals: 2,
        country_iso: "GB",
    },
    CurrencyOption {
        code: "KES",
        symbol: "KES",
        name: "Kenyan Shilling",
        decimals: 0,
        country_iso: "KE",
    },
    CurrencyOption {
        code: "UGX",
        symbol: "UGX",
        name: "Ugandan Shilling",
        decimals: 0,
        country_iso: "UG",
    },
    CurrencyOption {
        code: "TZS",
        symbol: "TZS",
        name: "Tanzanian Shilling",
        decimals: 0,
        country_iso: "TZ",
    },
    CurrencyOption {
        code: "BIF",
        symbol: "BIF",
        name: "Burundian Franc",
        decimals: 0,
        country_iso: "BI",
    },
    CurrencyOption {
        code: "CDF",
        symbol: "CDF",
        name: "Congolese Franc",
        decimals: 0,
        country_iso: "CD",
    },
    CurrencyOption {
        code: "CAD",
        symbol: "CA$",
        name: "Canadian Dollar",
        decimals: 2,
        country_iso: "CA",
    },
    CurrencyOption {
        code: "CHF",
        symbol: "CHF",
        name: "Swiss Franc",
        decimals: 2,
        country_iso: "CH",
    },
    CurrencyOption {
        code: "ZAR",
        symbol: "ZAR",
        name: "South African Rand",
        decimals: 2,
        country_iso: "ZA",
    },
    CurrencyOption {
        code: "NGN",
        symbol: "₦",
        name: "Nigerian Naira",
        decimals: 0,
        country_iso: "NG",
    },
    CurrencyOption {
        code: "GHS",
        symbol: "GH₵",
        name: "Ghanaian Cedi",
        decimals: 2,
        country_iso: "GH",
    },
    CurrencyOption {
        code: "AED",
        symbol: "AED",
        name: "UAE Dirham",
        decimals: 2,
        country_iso: "AE",
    },
    CurrencyOption {
        code: "CNY",
        symbol: "¥",
        name: "Chinese Yuan",
        decimals: 2,
        country_iso: "CN",
    },
];

pub fn find_currency(code: &str) -> Option<&'static CurrencyOption> {
    CURRENCIES
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(code))
}

pub fn currency_for_country_iso(iso: &str) -> &'static str {
    match iso.to_ascii_uppercase().as_str() {
        "RW" => "RWF",
        "US" => "USD",
        "CA" => "CAD",
        "GB" => "GBP",
        "BE" | "FR" | "DE" | "NL" | "IT" | "ES" | "PT" | "AT" | "IE" | "FI" => "EUR",
        "KE" => "KES",
        "UG" => "UGX",
        "TZ" => "TZS",
        "BI" => "BIF",
        "CD" => "CDF",
        "CH" => "CHF",
        "ZA" => "ZAR",
        "NG" => "NGN",
        "GH" => "GHS",
        "AE" => "AED",
        "CN" => "CNY",
        _ => "RWF",
    }
}

pub fn convert_from_rwf(amount_rwf: Decimal, code: &str, rate_from_rwf: Decimal) -> Decimal {
    if code.eq_ignore_ascii_case("RWF") || rate_from_rwf <= Decimal::ZERO {
        amount_rwf
    } else {
        amount_rwf * rate_from_rwf
    }
}

fn format_decimal_grouped(val: Decimal, decimals: u32) -> String {
    if decimals == 0 {
        return format_grouped_i128(val.round().to_i128().unwrap_or(0));
    }
    let scale = Decimal::from(100);
    let cents = (val * scale).round().to_i128().unwrap_or(0);
    let sign = if cents < 0 { "-" } else { "" };
    let abs_cents = cents.unsigned_abs();
    let whole = (abs_cents / 100) as i128;
    let frac = abs_cents % 100;
    format!("{sign}{}.{frac:02}", format_grouped_i128(whole))
}

pub fn format_display_money(amount_rwf: Decimal, code: &str, rate_from_rwf: Decimal) -> String {
    if code.eq_ignore_ascii_case("RWF") {
        return format_rwf(amount_rwf);
    }
    let opt = find_currency(code);
    let decimals = opt.map(|c| c.decimals).unwrap_or(2);
    let converted = convert_from_rwf(amount_rwf, code, rate_from_rwf);
    format!("{} {}", format_decimal_grouped(converted, decimals), code)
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
    format_decimal_grouped(converted, decimals)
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
    let formatted = format_decimal_grouped(converted, decimals);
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
    let grouped = format_decimal_grouped(converted, decimals);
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
        format_decimal_grouped(converted, find_currency(code).map(|c| c.decimals).unwrap_or(2))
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
        format_decimal_grouped(converted, decimals)
    }
}
