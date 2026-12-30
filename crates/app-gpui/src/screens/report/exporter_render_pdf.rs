//! Printable 0px A4 PDF report renderer (2-page summary by default + optional multi-page appendix).

use umuryango_core_domain::models::{LoanDirection, TransactionType};
use umuryango_i18n::{t, t_args, t_dyn};

use crate::screens::dashboard::formatters::{format_rwf, format_signed_rwf};

use super::exporter_canvas::{PdfBuilder, truncate_chars};
use super::exporter_render::{active_bars, active_categories};
use super::types::ReportSnapshot;

const FAMILION_LOGO_PNG: &[u8] = include_bytes!("../../../../../assets/branding/logo.png");

const PDF_DARK: (f32, f32, f32) = (0.043, 0.035, 0.039); // #0b090a
const PDF_PURPLE_DEEP: (f32, f32, f32) = (0.212, 0.161, 0.345); // #362958
const PDF_PURPLE: (f32, f32, f32) = (0.388, 0.310, 0.588); // #634f96
const PDF_PURPLE_LIGHT: (f32, f32, f32) = (0.471, 0.384, 0.690); // #7862b0
const PDF_LAVENDER_TEXT: (f32, f32, f32) = (0.835, 0.808, 0.910);
const PDF_GOLD: (f32, f32, f32) = (1.000, 0.776, 0.027); // #ffc607
const PDF_MUTED: (f32, f32, f32) = (0.431, 0.416, 0.451);
const PDF_BORDER: (f32, f32, f32) = (0.878, 0.863, 0.910);
const PDF_SURFACE: (f32, f32, f32) = (0.957, 0.945, 0.980); // #f4f1fa
const PDF_RED: (f32, f32, f32) = (0.898, 0.220, 0.231); // #e5383b
const PDF_TEAL: (f32, f32, f32) = (0.165, 0.616, 0.561); // #2a9d8f
const PDF_AMBER_BG: (f32, f32, f32) = (1.000, 0.973, 0.863); // #fff8dc
const PDF_AMBER_LINE: (f32, f32, f32) = (0.851, 0.608, 0.0);
const PDF_WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);

/// Renders a crisp `0px` A4 PDF statement (2-page summary by default, or multi-page ledger book if `include_appendix`).
pub fn render_report_pdf(snap: &ReportSnapshot, include_appendix: bool) -> Vec<u8> {
    let loc = snap.locale;
    let mut pdf = PdfBuilder::new_a4();
    if let Some((w, h, rgb)) = decode_png_rgb_over_bg(FAMILION_LOGO_PNG, [54, 41, 88], 128) {
        pdf.add_rgb_image("ImLogo", w, h, rgb);
    }
    let total_pages_est = if include_appendix {
        2 + snap.period_transactions.len().div_ceil(36).max(1)
    } else {
        2
    };

    // === PAGE 1: Executive Summary, Velocity, Cashflow & Categories ===
    draw_pdf_header(&mut pdf, snap, false);

    let notice = if snap.is_family {
        t(loc, |m| m.report.family_audit_notice)
    } else {
        t(loc, |m| m.report.personal_isolation_notice)
    };
    pdf.fill_rounded_rect(36.0, 102.0, 523.0, 26.0, 6.0, PDF_SURFACE);
    pdf.stroke_rounded_rect(36.0, 102.0, 523.0, 26.0, 6.0, 0.75, PDF_BORDER);
    pdf.fill_rounded_rect(36.0, 102.0, 4.5, 26.0, 2.0, PDF_PURPLE);
    pdf.text(
        48.0,
        118.5,
        8.5,
        false,
        PDF_PURPLE_DEEP,
        &truncate_chars(&notice, 88),
    );

    // 4 KPI Cards
    let kpis = [
        (
            t(loc, |m| m.report.opening_balance),
            format_rwf(snap.metrics.opening_balance),
            PDF_PURPLE,
            PDF_DARK,
        ),
        (
            t(loc, |m| m.report.external_income),
            format_rwf(snap.metrics.external_income),
            PDF_TEAL,
            PDF_TEAL,
        ),
        (
            t(loc, |m| m.report.expenses),
            format_rwf(snap.metrics.expenses),
            PDF_RED,
            PDF_RED,
        ),
        (
            t(loc, |m| m.report.closing_balance),
            format_rwf(snap.metrics.closing_balance),
            PDF_PURPLE_DEEP,
            PDF_PURPLE_DEEP,
        ),
    ];
    for (idx, (lbl, val, accent, val_col)) in kpis.iter().enumerate() {
        let bx = 36.0 + (idx as f32) * 133.0;
        pdf.fill_rounded_rect(bx, 138.0, 124.0, 54.0, 6.0, PDF_WHITE);
        pdf.stroke_rounded_rect(bx, 138.0, 124.0, 54.0, 6.0, 0.75, PDF_BORDER);
        pdf.fill_rounded_rect(bx + 8.0, 143.0, 28.0, 3.0, 1.5, *accent);
        pdf.text(
            bx + 8.0,
            158.0,
            7.5,
            false,
            PDF_MUTED,
            &truncate_chars(lbl, 20),
        );
        pdf.text(
            bx + 8.0,
            180.0,
            10.0,
            true,
            *val_col,
            &truncate_chars(val, 18),
        );
    }

    // Net flow + savings rate bar
    pdf.fill_rounded_rect(36.0, 202.0, 523.0, 28.0, 6.0, PDF_SURFACE);
    pdf.stroke_rounded_rect(36.0, 202.0, 523.0, 28.0, 6.0, 0.75, PDF_PURPLE_LIGHT);
    let net_col = if snap.metrics.net_cash_flow.is_sign_negative() {
        PDF_RED
    } else {
        PDF_TEAL
    };
    pdf.text(
        46.0,
        219.5,
        9.5,
        true,
        PDF_PURPLE_DEEP,
        &format!(
            "{}: {}",
            t(loc, |m| m.report.net_cash_flow),
            format_rwf(snap.metrics.net_cash_flow)
        ),
    );
    pdf.text_right(
        548.0,
        219.5,
        9.0,
        true,
        net_col,
        &format!(
            "{}: {:.1}%",
            t(loc, |m| m.report.savings_rate),
            snap.metrics.savings_rate_pct
        ),
    );

    // Money Velocity Matrix
    let mut y = 248.0;
    pdf.text(
        36.0,
        y,
        10.5,
        true,
        PDF_PURPLE_DEEP,
        &t(loc, |m| m.report.money_velocity_title),
    );
    y += 8.0;
    pdf.fill_rounded_rect(36.0, y, 523.0, 58.0, 6.0, PDF_SURFACE);
    pdf.stroke_rounded_rect(36.0, y, 523.0, 58.0, 6.0, 0.75, PDF_BORDER);
    let vcols = [
        (
            t(loc, |m| m.report.velocity_per_day),
            snap.metrics.income_velocity.per_day,
            snap.metrics.expense_velocity.per_day,
        ),
        (
            t(loc, |m| m.report.velocity_per_week),
            snap.metrics.income_velocity.per_week,
            snap.metrics.expense_velocity.per_week,
        ),
        (
            t(loc, |m| m.report.velocity_per_month),
            snap.metrics.income_velocity.per_month,
            snap.metrics.expense_velocity.per_month,
        ),
        (
            t(loc, |m| m.report.velocity_per_year),
            snap.metrics.income_velocity.per_year,
            snap.metrics.expense_velocity.per_year,
        ),
    ];
    for (idx, (lbl, inc, exp)) in vcols.iter().enumerate() {
        let vx = 46.0 + (idx as f32) * 129.0;
        pdf.text(vx, y + 16.0, 8.0, true, PDF_MUTED, &truncate_chars(lbl, 16));
        pdf.text(
            vx,
            y + 32.0,
            8.5,
            false,
            PDF_TEAL,
            &format!("+{}", format_rwf(*inc)),
        );
        pdf.text(
            vx,
            y + 48.0,
            8.5,
            false,
            PDF_RED,
            &format!("-{}", format_rwf(*exp)),
        );
    }

    // Period Cashflow Table
    y += 80.0;
    let (bars_key, bars) = active_bars(snap);
    pdf.text(36.0, y, 10.5, true, PDF_DARK, &t_dyn(loc, bars_key));
    y += 10.0;
    for b in bars.iter().take(12) {
        pdf.stroke_rect(36.0, y, 523.0, 18.0, 0.5, PDF_BORDER);
        pdf.text(
            44.0,
            y + 12.0,
            8.5,
            true,
            PDF_DARK,
            &truncate_chars(&b.label, 14),
        );
        pdf.text(
            170.0,
            y + 12.0,
            8.5,
            false,
            PDF_TEAL,
            &format!("+{}", format_rwf(b.income)),
        );
        pdf.text(
            340.0,
            y + 12.0,
            8.5,
            false,
            PDF_RED,
            &format!("-{}", format_rwf(b.expense)),
        );
        pdf.text_right(
            550.0,
            y + 12.0,
            8.5,
            false,
            PDF_DARK,
            &format_rwf(b.income - b.expense),
        );
        y += 18.0;
    }

    // Categories Section
    y += 20.0;
    pdf.text(
        36.0,
        y,
        10.5,
        true,
        PDF_DARK,
        &t(loc, |m| m.report.expenses_by_category),
    );
    y += 10.0;
    let cats = active_categories(snap);
    if cats.is_empty() {
        pdf.text(
            36.0,
            y + 12.0,
            8.5,
            false,
            PDF_MUTED,
            &t(loc, |m| m.report.no_categories_in_period),
        );
    } else {
        for cat in cats.iter().take(6) {
            pdf.stroke_rect(36.0, y, 523.0, 18.0, 0.5, PDF_BORDER);
            pdf.text(
                44.0,
                y + 12.0,
                8.5,
                false,
                PDF_DARK,
                &truncate_chars(&cat.name, 34),
            );
            pdf.text_right(
                460.0,
                y + 12.0,
                8.5,
                false,
                PDF_DARK,
                &format_rwf(cat.amount),
            );
            pdf.text_right(
                550.0,
                y + 12.0,
                8.5,
                true,
                PDF_MUTED,
                &format!("{}%", cat.share_pct),
            );
            y += 18.0;
        }
    }
    draw_pdf_footer(&mut pdf, snap, 1, total_pages_est);

    // === PAGE 2: Wallets / Custody, Handovers Audit, Loans, Recurring & Projects ===
    pdf.next_page();
    draw_pdf_header(&mut pdf, snap, false);
    let mut y2 = 108.0;

    let wallets_title = if snap.is_family {
        t(loc, |m| m.report.custody_who_holds_what)
    } else {
        t(loc, |m| m.report.personal_wallets_breakdown)
    };
    pdf.text(36.0, y2, 10.5, true, PDF_DARK, &wallets_title);
    y2 += 10.0;
    for w in snap.wallets.iter().take(10) {
        pdf.stroke_rect(36.0, y2, 523.0, 18.0, 0.5, PDF_BORDER);
        pdf.text(
            44.0,
            y2 + 12.0,
            8.5,
            true,
            PDF_DARK,
            &truncate_chars(&w.name, 26),
        );
        pdf.text(
            230.0,
            y2 + 12.0,
            8.5,
            false,
            PDF_MUTED,
            &truncate_chars(&w.custodian_name, 24),
        );
        pdf.text_right(
            550.0,
            y2 + 12.0,
            8.5,
            true,
            PDF_TEAL,
            &format_rwf(w.balance),
        );
        y2 += 18.0;
    }

    y2 += 18.0;
    pdf.fill_rounded_rect(36.0, y2, 523.0, 42.0, 6.0, PDF_AMBER_BG);
    pdf.stroke_rounded_rect(36.0, y2, 523.0, 42.0, 6.0, 0.85, PDF_GOLD);
    pdf.fill_rounded_rect(36.0, y2, 4.5, 42.0, 2.0, PDF_GOLD);
    pdf.text(
        48.0,
        y2 + 15.0,
        9.0,
        true,
        PDF_PURPLE_DEEP,
        &t(loc, |m| m.report.handover_audit_title),
    );
    pdf.text(
        48.0,
        y2 + 31.0,
        8.5,
        false,
        PDF_DARK,
        &format!(
            "{}: {} ({} transfers)",
            t(loc, |m| m.report.handover_audit_total),
            format_rwf(snap.metrics.handover_audit_total),
            snap.metrics.handover_count
        ),
    );

    y2 += 62.0;
    pdf.text(
        36.0,
        y2,
        10.5,
        true,
        PDF_PURPLE_DEEP,
        &t(loc, |m| m.report.true_net_worth_title),
    );
    y2 += 8.0;
    pdf.fill_rounded_rect(36.0, y2, 523.0, 38.0, 6.0, PDF_PURPLE_DEEP);
    pdf.stroke_rounded_rect(36.0, y2, 523.0, 38.0, 6.0, 0.75, PDF_PURPLE);
    pdf.text(
        46.0,
        y2 + 15.0,
        8.0,
        false,
        PDF_LAVENDER_TEXT,
        &truncate_chars(&t(loc, |m| m.report.net_worth_formula), 66),
    );
    pdf.text_right(
        548.0,
        y2 + 24.0,
        11.5,
        true,
        PDF_GOLD,
        &format_rwf(snap.all.true_net_worth),
    );

    y2 += 52.0;
    pdf.text(
        36.0,
        y2,
        10.5,
        true,
        PDF_DARK,
        &t(loc, |m| m.report.loans_debts_title),
    );
    y2 += 10.0;
    for l in snap.all.loans.iter().take(6) {
        pdf.stroke_rect(36.0, y2, 523.0, 18.0, 0.5, PDF_BORDER);
        let dir = match l.direction {
            LoanDirection::Lent => t(loc, |m| m.report.direction_lent),
            LoanDirection::Borrowed => t(loc, |m| m.report.direction_borrowed),
        };
        pdf.text(
            44.0,
            y2 + 12.0,
            8.5,
            true,
            PDF_DARK,
            &truncate_chars(&l.counterparty, 26),
        );
        pdf.text(
            230.0,
            y2 + 12.0,
            8.0,
            false,
            PDF_MUTED,
            &truncate_chars(&dir, 22),
        );
        pdf.text_right(
            550.0,
            y2 + 12.0,
            8.5,
            false,
            PDF_DARK,
            &format_rwf(l.remaining),
        );
        y2 += 18.0;
    }

    y2 += 18.0;
    pdf.text(
        36.0,
        y2,
        10.5,
        true,
        PDF_DARK,
        &t(loc, |m| m.report.completed_active_projects),
    );
    y2 += 10.0;
    for p in snap.all.projects.iter().take(6) {
        pdf.stroke_rect(36.0, y2, 523.0, 18.0, 0.5, PDF_BORDER);
        pdf.text(
            44.0,
            y2 + 12.0,
            8.5,
            false,
            PDF_DARK,
            &truncate_chars(&p.name, 34),
        );
        pdf.text_right(
            460.0,
            y2 + 12.0,
            8.5,
            false,
            PDF_TEAL,
            &format_rwf(p.allocated_amount),
        );
        pdf.text_right(
            550.0,
            y2 + 12.0,
            8.5,
            true,
            PDF_DARK,
            &format!("{}%", p.pct),
        );
        y2 += 18.0;
    }

    draw_pdf_footer(&mut pdf, snap, 2, total_pages_est);

    // === PAGES 3+: Full Line-by-Line Transaction Appendix ===
    if include_appendix {
        let rows = &snap.period_transactions;
        let per_page = 36usize;
        let chunks: Vec<_> = if rows.is_empty() {
            vec![&rows[..]]
        } else {
            rows.chunks(per_page).collect()
        };
        for (page_idx, chunk) in chunks.iter().enumerate() {
            pdf.next_page();
            draw_pdf_header(&mut pdf, snap, true);
            let mut ay = 104.0;
            pdf.text(
                36.0,
                ay,
                10.0,
                true,
                PDF_DARK,
                &t(loc, |m| m.report.ledger_appendix_title),
            );
            ay += 10.0;
            pdf.fill_rounded_rect(36.0, ay, 523.0, 18.0, 4.0, PDF_PURPLE_DEEP);
            pdf.text(
                42.0,
                ay + 12.0,
                7.5,
                true,
                PDF_WHITE,
                &t(loc, |m| m.report.col_date),
            );
            pdf.text(
                98.0,
                ay + 12.0,
                7.5,
                true,
                PDF_WHITE,
                &t(loc, |m| m.report.col_category),
            );
            pdf.text(
                196.0,
                ay + 12.0,
                7.5,
                true,
                PDF_WHITE,
                &t(loc, |m| m.report.col_description),
            );
            pdf.text(
                366.0,
                ay + 12.0,
                7.5,
                true,
                PDF_WHITE,
                &t(loc, |m| m.report.col_wallet),
            );
            pdf.text_right(
                552.0,
                ay + 12.0,
                7.5,
                true,
                PDF_WHITE,
                &t(loc, |m| m.report.col_amount),
            );
            ay += 18.0;

            if chunk.is_empty() {
                pdf.text(
                    42.0,
                    ay + 14.0,
                    8.5,
                    false,
                    PDF_MUTED,
                    &t(loc, |m| m.report.no_data_in_period),
                );
            } else {
                for row in *chunk {
                    pdf.stroke_rect(36.0, ay, 523.0, 17.0, 0.4, PDF_BORDER);
                    pdf.text(
                        42.0,
                        ay + 12.0,
                        7.5,
                        false,
                        PDF_MUTED,
                        &row.tx_date.format("%Y-%m-%d").to_string(),
                    );
                    pdf.text(
                        98.0,
                        ay + 12.0,
                        7.5,
                        false,
                        PDF_DARK,
                        &truncate_chars(&row.category, 16),
                    );
                    pdf.text(
                        196.0,
                        ay + 12.0,
                        7.5,
                        false,
                        PDF_DARK,
                        &truncate_chars(&row.description, 28),
                    );
                    pdf.text(
                        366.0,
                        ay + 12.0,
                        7.5,
                        false,
                        PDF_MUTED,
                        &truncate_chars(&row.wallet_name, 16),
                    );
                    let amt_col = match row.tx_type {
                        TransactionType::Income => PDF_TEAL,
                        TransactionType::Expense => PDF_RED,
                        TransactionType::Handover => PDF_AMBER_LINE,
                    };
                    pdf.text_right(
                        552.0,
                        ay + 12.0,
                        7.5,
                        true,
                        amt_col,
                        &format_signed_rwf(row.tx_type, row.amount),
                    );
                    ay += 17.0;
                }
            }
            draw_pdf_footer(&mut pdf, snap, 3 + page_idx, total_pages_est);
        }
    }

    pdf.finish()
}

fn draw_pdf_header(pdf: &mut PdfBuilder, snap: &ReportSnapshot, is_appendix: bool) {
    let loc = snap.locale;
    pdf.fill_rect(0.0, 0.0, 595.0, 80.0, PDF_PURPLE_DEEP);
    pdf.fill_rect(0.0, 76.5, 595.0, 3.5, PDF_GOLD);

    // Real Familion logo from assets/branding/logo.png
    pdf.draw_image("ImLogo", 36.0, 18.0, 42.0, 42.0);

    pdf.text(86.0, 33.0, 16.5, true, PDF_WHITE, "FAMILION");
    let sub = if is_appendix {
        t(loc, |m| m.report.pdf_appendix_subtitle)
    } else {
        t(loc, |m| m.report.pdf_summary_subtitle)
    };
    pdf.text(
        86.0,
        51.0,
        9.0,
        false,
        PDF_LAVENDER_TEXT,
        &format!("{} - {}", snap.scope_title, sub),
    );
    pdf.text_right(559.0, 33.0, 11.5, true, PDF_WHITE, &snap.window.title);
    pdf.text_right(559.0, 51.0, 8.5, false, PDF_GOLD, &snap.window.range_label);
}

fn draw_pdf_footer(pdf: &mut PdfBuilder, snap: &ReportSnapshot, page: usize, total: usize) {
    let loc = snap.locale;
    pdf.stroke_rect(36.0, 806.0, 523.0, 0.5, 0.5, PDF_BORDER);
    pdf.text(
        36.0,
        822.0,
        8.0,
        false,
        PDF_MUTED,
        &t(loc, |m| m.report.footer_tagline),
    );
    let page_lbl = t_args(
        loc,
        |m| m.report.pdf_page_label,
        &[("page", &page.to_string()), ("total", &total.to_string())],
    );
    pdf.text_right(559.0, 822.0, 8.0, false, PDF_MUTED, &page_lbl);
}

fn decode_png_rgb_over_bg(
    png_bytes: &[u8],
    bg_rgb: [u8; 3],
    target_size: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let src_w = info.width;
    let src_h = info.height;
    if src_w == 0 || src_h == 0 || target_size == 0 {
        return None;
    }

    let bpp = match info.color_type {
        png::ColorType::Rgba => 4usize,
        png::ColorType::Rgb => 3usize,
        _ => return None,
    };

    let dst = target_size;
    let mut out = Vec::with_capacity((dst * dst * 3) as usize);
    for dy in 0..dst {
        let sy0 = (dy * src_h) / dst;
        let sy1 = (((dy + 1) * src_h) / dst).max(sy0 + 1).min(src_h);
        for dx in 0..dst {
            let sx0 = (dx * src_w) / dst;
            let sx1 = (((dx + 1) * src_w) / dst).max(sx0 + 1).min(src_w);
            let mut r_acc = 0u32;
            let mut g_acc = 0u32;
            let mut b_acc = 0u32;
            let mut count = 0u32;
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let idx = ((sy * src_w + sx) as usize) * bpp;
                    let (r, g, b, a) = if bpp == 4 {
                        (buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3])
                    } else {
                        (buf[idx], buf[idx + 1], buf[idx + 2], 255)
                    };
                    let alpha = a as u32;
                    let inv = 255 - alpha;
                    r_acc += (r as u32 * alpha + bg_rgb[0] as u32 * inv) / 255;
                    g_acc += (g as u32 * alpha + bg_rgb[1] as u32 * inv) / 255;
                    b_acc += (b as u32 * alpha + bg_rgb[2] as u32 * inv) / 255;
                    count += 1;
                }
            }
            out.push((r_acc / count) as u8);
            out.push((g_acc / count) as u8);
            out.push((b_acc / count) as u8);
        }
    }
    Some((dst, dst, out))
}
