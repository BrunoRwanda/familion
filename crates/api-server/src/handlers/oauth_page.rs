use actix_web::HttpResponse;
use umuryango_i18n::{Locale, t};

const BRAND_ICON_PNG: &[u8] = include_bytes!("../../../../assets/branding/icon.png");

pub async fn branding_icon() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("image/png")
        .insert_header(("Cache-Control", "public, max-age=86400"))
        .body(BRAND_ICON_PNG)
}

pub(crate) enum OAuthHtmlOutcome {
    SignInSuccess,
    EmailLinkedSuccess,
    NeedsRegistration,
    Failed,
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_app_return_url(public_web_url: &str) -> String {
    let trimmed = public_web_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        "/app".to_string()
    } else if trimmed.ends_with("/app") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/app")
    }
}

pub(crate) fn oauth_html_page(
    locale: Locale,
    outcome: OAuthHtmlOutcome,
    detail: &str,
    public_web_url: &str,
) -> HttpResponse {
    let (title, heading, subtitle, is_ok) = match outcome {
        OAuthHtmlOutcome::SignInSuccess => (
            t(locale, |m| m.auth.oauth_signin_title),
            t(locale, |m| m.auth.oauth_signin_heading),
            t(locale, |m| m.auth.oauth_signin_subtitle),
            true,
        ),
        OAuthHtmlOutcome::EmailLinkedSuccess => (
            t(locale, |m| m.auth.oauth_email_linked_title),
            t(locale, |m| m.auth.oauth_email_linked_heading),
            t(locale, |m| m.auth.oauth_email_linked_subtitle),
            true,
        ),
        OAuthHtmlOutcome::NeedsRegistration => (
            t(locale, |m| m.auth.oauth_register_title),
            t(locale, |m| m.auth.oauth_register_heading),
            t(locale, |m| m.auth.oauth_register_subtitle),
            true,
        ),
        OAuthHtmlOutcome::Failed => (
            t(locale, |m| m.auth.oauth_failed_title),
            t(locale, |m| m.auth.oauth_failed_heading),
            if detail.trim().is_empty() {
                t(locale, |m| m.auth.google_auth_failed)
            } else {
                detail.trim().to_string()
            },
            false,
        ),
    };

    let alert_text = if is_ok {
        t(locale, |m| m.auth.oauth_alert_success)
    } else {
        t(locale, |m| m.auth.oauth_alert_failed)
    };
    let return_btn = t(locale, |m| m.auth.oauth_return_btn);
    let closing_hint = t(locale, |m| m.auth.oauth_closing_hint);
    let app_url = build_app_return_url(public_web_url);

    let (status_color, status_bg, status_border, status_role, status_icon_svg, alert_icon_svg) =
        if is_ok {
            (
                "#2a9d8f",
                "rgba(42, 157, 143, 0.12)",
                "rgba(42, 157, 143, 0.34)",
                "status",
                r#"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/></svg>"#,
                r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#,
            )
        } else {
            (
                "#e5383b",
                "rgba(229, 56, 59, 0.12)",
                "rgba(229, 56, 59, 0.34)",
                "alert",
                r#"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>"#,
                r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>"#,
            )
        };

    let safe_title = escape_html(&title);
    let safe_heading = escape_html(&heading);
    let safe_subtitle = escape_html(&subtitle);
    let safe_alert = escape_html(&alert_text);
    let safe_return_btn = escape_html(&return_btn);
    let safe_app_url = escape_html(&app_url);
    let app_url_json = serde_json::to_string(&app_url).unwrap_or_else(|_| "\"/app\"".to_string());
    let closing_hint_json =
        serde_json::to_string(&closing_hint).unwrap_or_else(|_| "\"\"".to_string());

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{safe_title} — Familion</title>
  <link rel="icon" type="image/png" href="/branding/icon.png" />
  <style>
    :root {{
      --bg-canvas: #0b090a;
      --bg-surface: #161a1d;
      --bg-elevated: #362958;
      --primary: #634f96;
      --primary-hover: #7862b0;
      --primary-pressed: #4e3d7a;
      --gold: #ffc607;
      --text-primary: #ffffff;
      --text-secondary: #f5f3f4;
      --text-muted: #b1a7a6;
      --border-subtle: rgba(177, 167, 166, 0.16);
      --status-color: {status_color};
      --status-bg: {status_bg};
      --status-border: {status_border};
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      display: flex;
      align-items: center;
      justify-content: center;
      background:
        radial-gradient(640px 420px at 50% 0%, rgba(99, 79, 150, 0.28), transparent 70%),
        radial-gradient(480px 320px at 85% 100%, rgba(255, 198, 7, 0.08), transparent 65%),
        var(--bg-canvas);
      color: var(--text-primary);
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      padding: 24px;
      -webkit-font-smoothing: antialiased;
    }}
    .card {{
      position: relative;
      max-width: 440px;
      width: 100%;
      background: var(--bg-surface);
      border: 1px solid var(--border-subtle);
      border-radius: 20px;
      padding: 32px 28px 28px;
      box-shadow: 0 24px 64px rgba(0, 0, 0, 0.55), 0 0 0 1px rgba(99, 79, 150, 0.18);
      overflow: hidden;
    }}
    .card::before {{
      content: "";
      position: absolute;
      inset: 0 0 auto 0;
      height: 4px;
      background: linear-gradient(90deg, var(--primary) 0%, var(--primary-hover) 62%, var(--gold) 100%);
    }}
    .brand {{
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 12px;
      margin-bottom: 24px;
    }}
    .brand-logo {{
      width: 44px;
      height: 44px;
      border-radius: 12px;
      object-fit: cover;
      background: var(--bg-elevated);
      border: 1px solid rgba(255, 198, 7, 0.35);
      box-shadow: 0 8px 20px rgba(54, 41, 88, 0.45);
    }}
    .brand-name {{
      font-size: 16px;
      font-weight: 800;
      letter-spacing: 0.14em;
      color: var(--text-primary);
    }}
    .status-icon {{
      width: 56px;
      height: 56px;
      margin: 0 auto 16px;
      border-radius: 16px;
      display: flex;
      align-items: center;
      justify-content: center;
      background: var(--status-bg);
      border: 1px solid var(--status-border);
      color: var(--status-color);
    }}
    h1 {{
      margin: 0 0 8px;
      font-size: 22px;
      font-weight: 700;
      line-height: 1.25;
      text-align: center;
      color: var(--text-primary);
    }}
    .subtitle {{
      margin: 0 0 22px;
      font-size: 14px;
      line-height: 1.55;
      text-align: center;
      color: var(--text-muted);
    }}
    .alert {{
      display: flex;
      align-items: flex-start;
      gap: 10px;
      padding: 13px 14px;
      border-radius: 12px;
      background: var(--status-bg);
      border: 1px solid var(--status-border);
      color: var(--text-secondary);
      font-size: 13px;
      line-height: 1.45;
      margin-bottom: 22px;
      text-align: left;
    }}
    .alert-icon {{
      flex: 0 0 auto;
      color: var(--status-color);
      margin-top: 1px;
    }}
    .actions {{
      display: flex;
      flex-direction: column;
      gap: 10px;
    }}
    .btn-primary {{
      appearance: none;
      width: 100%;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 8px;
      padding: 13px 18px;
      border-radius: 12px;
      border: 1px solid rgba(255, 198, 7, 0.22);
      background: var(--primary);
      color: var(--text-primary);
      font-size: 14px;
      font-weight: 600;
      text-decoration: none;
      cursor: pointer;
      transition: background 150ms ease, transform 120ms ease, box-shadow 150ms ease;
      box-shadow: 0 8px 24px rgba(99, 79, 150, 0.35);
    }}
    .btn-primary:hover {{
      background: var(--primary-hover);
      box-shadow: 0 10px 28px rgba(120, 98, 176, 0.45);
    }}
    .btn-primary:active {{
      background: var(--primary-pressed);
      transform: translateY(1px);
    }}
    @media (max-width: 480px) {{
      .card {{ padding: 28px 20px 24px; border-radius: 16px; }}
      h1 {{ font-size: 20px; }}
    }}
  </style>
</head>
<body>
  <main class="card">
    <div class="brand">
      <img class="brand-logo" src="/branding/icon.png" alt="Familion" width="44" height="44" />
      <span class="brand-name">FAMILION</span>
    </div>
    <div class="status-icon">{status_icon_svg}</div>
    <h1>{safe_heading}</h1>
    <p class="subtitle">{safe_subtitle}</p>
    <div class="alert" role="{status_role}" id="return-alert">
      <span class="alert-icon">{alert_icon_svg}</span>
      <span id="return-alert-text">{safe_alert}</span>
    </div>
    <div class="actions">
      <a class="btn-primary" id="return-app-btn" href="{safe_app_url}">
        <span>{safe_return_btn}</span>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="5" y1="12" x2="19" y2="12"/><polyline points="12 5 19 12 12 19"/></svg>
      </a>
    </div>
  </main>
  <script>
    (function () {{
      var appUrl = {app_url_json};
      var closingHint = {closing_hint_json};
      var isOk = {is_ok_js};
      var btn = document.getElementById("return-app-btn");
      var alertText = document.getElementById("return-alert-text");

      function returnToApp(event) {{
        if (event) event.preventDefault();
        try {{
          if (window.opener && !window.opener.closed) {{
            window.opener.focus();
            window.close();
            return;
          }}
        }} catch (_) {{}}
        window.close();
        window.setTimeout(function () {{
          window.location.assign(appUrl);
        }}, 250);
      }}

      if (btn) {{
        btn.addEventListener("click", returnToApp);
      }}

      if (isOk && window.opener && !window.opener.closed) {{
        if (alertText && closingHint) {{
          alertText.textContent = closingHint;
        }}
        window.setTimeout(function () {{
          returnToApp();
        }}, 1800);
      }}
    }})();
  </script>
</body>
</html>"#,
        lang = locale.as_str(),
        safe_title = safe_title,
        safe_heading = safe_heading,
        safe_subtitle = safe_subtitle,
        safe_alert = safe_alert,
        safe_return_btn = safe_return_btn,
        safe_app_url = safe_app_url,
        status_color = status_color,
        status_bg = status_bg,
        status_border = status_border,
        status_role = status_role,
        status_icon_svg = status_icon_svg,
        alert_icon_svg = alert_icon_svg,
        app_url_json = app_url_json,
        closing_hint_json = closing_hint_json,
        is_ok_js = if is_ok { "true" } else { "false" },
    );

    if is_ok {
        HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(html)
    } else {
        HttpResponse::BadRequest()
            .content_type("text/html; charset=utf-8")
            .body(html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::body::to_bytes;

    #[actix_web::test]
    async fn oauth_html_page_renders_logo_alert_and_return_button() {
        let resp = oauth_html_page(
            Locale::En,
            OAuthHtmlOutcome::EmailLinkedSuccess,
            "",
            "http://localhost:3344/",
        );
        assert_eq!(resp.status(), 200);
        let body = to_bytes(resp.into_body()).await.expect("body bytes");
        let html = std::str::from_utf8(&body).expect("utf8 html");
        assert!(html.contains("/branding/icon.png"));
        assert!(html.contains("id=\"return-alert\""));
        assert!(html.contains("id=\"return-app-btn\""));
        assert!(html.contains("http://localhost:3344/app"));
        assert!(html.contains("Return to Familion"));
    }

    #[actix_web::test]
    async fn oauth_html_page_supports_rw_and_escapes_error_detail() {
        let resp = oauth_html_page(
            Locale::Rw,
            OAuthHtmlOutcome::Failed,
            "<script>alert(1)</script>",
            "https://familion.app",
        );
        assert_eq!(resp.status(), 400);
        let body = to_bytes(resp.into_body()).await.expect("body bytes");
        let html = std::str::from_utf8(&body).expect("utf8 html");
        assert!(html.contains("lang=\"rw\""));
        assert!(html.contains("Subira muri Familion"));
        assert!(html.contains("https://familion.app/app"));
        assert!(!html.contains("<script>alert(1)</script>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    }

    #[actix_web::test]
    async fn branding_icon_returns_png_bytes() {
        let resp = branding_icon().await;
        assert_eq!(resp.status(), 200);
        let body = to_bytes(resp.into_body()).await.expect("png bytes");
        assert!(body.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
