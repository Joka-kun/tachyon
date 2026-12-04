//! LuCI shell, login page, translations and static asset resolution.
//!
//! This module is a presentation adapter. HTTP routing remains in api.rs;
//! the parent ubus_bridge module re-exports the existing entry points.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

use super::file_mtime_ns;
use crate::crypto_gen;

static TRANSLATIONS_RU_JS: OnceLock<String> = OnceLock::new();
static TRANSLATIONS_RU_ETAG: OnceLock<String> = OnceLock::new();

/// Tachyon SVG favicon matching the topbar mark (blue ring + lightning bolt).
pub const TACHYON_FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#0a84ff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m8 12 4-8 1 6h3l-4 8-1-6z"/></svg>"##;

/// Generate the LuCI HTML shell with the `tachyon-ui` design system and animated superluminal SVG background.
#[cfg_attr(not(test), allow(dead_code))]
fn sanitize_luci_subview(subview: Option<&str>) -> Option<&str> {
    subview.map(|s| s.trim_matches('/')).filter(|s| {
        !s.is_empty()
            && s.len() <= 64
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    })
}

fn sanitize_luci_subview_segments(subview: Option<&str>) -> Vec<&str> {
    let Some(raw) = subview else {
        return Vec::new();
    };
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty()
            || seg.len() > 64
            || !seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        {
            return Vec::new();
        }
        out.push(seg);
        if out.len() > 4 {
            return Vec::new();
        }
    }
    out
}

const EARLY_THEME_APPLY_SCRIPT: &str = r##"<script>
(function() {
  try {
    var PRESETS = {
      "default-dark": ["dark","#0b0b0c","#141416","#1c1c1f","#26262b","#0a84ff","#409cff","#f5f5f7","#a1a1a6","#6e6e73","#30d158","#ff9f0a","#ff453a"],
      "default-light": ["light","#f5f7fb","#ffffff","#f1f5f9","#e2e8f0","#0a84ff","#005bb5","#0f172a","#334155","#475569","#15803d","#b45309","#b91c1c"],
      "legacy-dark": ["dark","#0d1117","#161b22","#1f2630","#28313d","#58a6ff","#79c0ff","#e6edf3","#8b949e","#6e7681","#3fb950","#d29922","#f85149"],
      "catppuccin": ["dark","#1e1e2e","#242436","#313244","#3b3d52","#89b4fa","#b4befe","#cdd6f4","#a6adc8","#7f849c","#a6e3a1","#f9e2af","#f38ba8"],
      "dracula": ["dark","#282a36","#2f3241","#383b4d","#44475a","#bd93f9","#d1b3ff","#f8f8f2","#b6bbd2","#6272a4","#50fa7b","#ffb86c","#ff5555"],
      "everforest": ["dark","#272e33","#2e383c","#374145","#414b50","#a7c080","#b8d194","#d3c6aa","#9da9a0","#7a8478","#83c092","#dbbc7f","#e67e80"],
      "gruvbox-material": ["dark","#1d2021","#282828","#32302f","#3c3836","#d8a657","#e78a4e","#d4be98","#a89984","#7c6f64","#a9b665","#e78a4e","#ea6962"],
      "monokai": ["dark","#272822","#2e2f29","#383a32","#46483e","#a6e22e","#c4f35c","#f8f8f2","#c2c2b4","#75715e","#a6e22e","#e6db74","#f92672"],
      "nord": ["dark","#2e3440","#343b49","#3b4252","#434c5e","#88c0d0","#8fbcbb","#eceff4","#d8dee9","#8190a5","#a3be8c","#ebcb8b","#bf616a"],
      "one-dark-pro": ["dark","#21252b","#282c34","#323842","#3e4451","#61afef","#82c4ff","#abb2bf","#8b93a2","#5c6370","#98c379","#e5c07b","#e06c75"],
      "tokyo-night": ["dark","#1a1b26","#202330","#292e42","#343b58","#7aa2f7","#9ab7ff","#c0caf5","#9aa5ce","#565f89","#9ece6a","#e0af68","#f7768e"],
      "solarized-dark": ["dark","#002b36","#073642","#0d414f","#144e5e","#268bd2","#2aa198","#eee8d5","#93a1a1","#657b83","#859900","#b58900","#dc322f"],
      "vesper": ["dark","#101010","#161616","#1f1f1f","#282828","#ffc799","#ffd8b8","#ffffff","#a0a0a0","#666666","#99ffe4","#ffc799","#ff8080"],
      "material-dark": ["dark","#121316","#1b1d22","#24272e","#2e323b","#82aaff","#a5c2ff","#eeffff","#b2ccd6","#697098","#c3e88d","#ffcb6b","#f07178"],
      "everforest-light": ["light","#edf2ec","#f8fbf7","#e2ebe0","#d4e2d2","#237a54","#1a6142","#1f2d27","#465c52","#687e74","#2d7a47","#b4690e","#c23b3b"],
      "material-light": ["light","#f1f3f6","#ffffff","#e8edf3","#dce4ef","#1a73e8","#1557b0","#1c1f24","#4b5563","#6b7280","#188038","#b06000","#d93025"],
      "apple-light": ["light","#f5f5f7","#ffffff","#ebebf0","#e2e2e8","#0071e3","#005bb5","#1d1d1f","#515154","#6e6e73","#248a3d","#b25000","#d70015"],
      "gruvbox-light": ["light","#f2e5bc","#fbf1c7","#ebdbb2","#dfcfa0","#076678","#427b58","#282828","#504945","#7c6f64","#79740e","#b57614","#9d0006"]
    };
    var FONT_SANS = {
      "system": "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Segoe UI\", \"Inter\", system-ui, sans-serif",
      "geometric": "\"Inter\", \"Segoe UI Variable\", \"Segoe UI\", \"Roboto\", \"Helvetica Neue\", Arial, sans-serif",
      "humanist": "\"Ubuntu\", \"Cantarell\", \"Noto Sans\", \"DejaVu Sans\", \"Segoe UI\", Tahoma, sans-serif",
      "mono": "var(--mono)",
      "serif": "\"Charter\", \"Iowan Old Style\", Georgia, \"Times New Roman\", serif"
    };
    var FONT_MONO = {
      "system": "\"SF Mono\", ui-monospace, \"Cascadia Code\", \"JetBrains Mono\", \"Fira Code\", Consolas, monospace",
      "jetbrains": "\"JetBrains Mono\", \"Fira Code\", \"Cascadia Code\", ui-monospace, Consolas, monospace",
      "cascadia": "\"Cascadia Code\", \"Cascadia Mono\", Consolas, \"Courier New\", monospace",
      "plex": "\"IBM Plex Mono\", \"Roboto Mono\", \"DejaVu Sans Mono\", ui-monospace, monospace"
    };
    var FONT_SIZE = { "compact": "13px", "normal": "14px", "large": "15px" };
    function hexRgb(hex, fallback) {
      var m = /^#([0-9a-f]{6})$/i.exec(String(hex || "").trim());
      if (!m) return fallback;
      var n = parseInt(m[1], 16);
      return ((n >> 16) & 255) + ", " + ((n >> 8) & 255) + ", " + (n & 255);
    }
    function isLightColor(hex) {
      var m = /^#([0-9a-f]{6})$/i.exec(String(hex || "").trim());
      if (!m) return false;
      var n = parseInt(m[1], 16);
      var lum = (0.2126 * ((n >> 16) & 255) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
      return lum > 0.56;
    }
    var mode = localStorage.getItem("tachyon_ui_theme_mode") || "manual";
    var tid = localStorage.getItem("tachyon_ui_theme_id") || "default-dark";
    if (mode !== "system" && mode !== "schedule" && !localStorage.getItem("tachyon_ui_theme_id") && localStorage.getItem("tachyon_color_scheme_v1") === "light") {
      tid = "default-light";
    }
    function toMin(raw, fb) {
      var m = /^(\d{1,2}):(\d{2})$/.exec(String(raw || "").trim());
      if (!m) return fb;
      var h = parseInt(m[1], 10), mn = parseInt(m[2], 10);
      return (h >= 0 && h <= 23 && mn >= 0 && mn <= 59) ? h * 60 + mn : fb;
    }
    if (mode === "system") {
      var prefersDark = true;
      try { prefersDark = !!(window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches); } catch (e) {}
      tid = prefersDark
        ? (localStorage.getItem("tachyon_ui_theme_dark_id") || "default-dark")
        : (localStorage.getItem("tachyon_ui_theme_light_id") || "default-light");
    } else if (mode === "schedule") {
      var st = toMin(localStorage.getItem("tachyon_ui_theme_schedule_start"), 22 * 60);
      var en = toMin(localStorage.getItem("tachyon_ui_theme_schedule_end"), 7 * 60);
      var nowD = new Date();
      var cur = nowD.getHours() * 60 + nowD.getMinutes();
      var isNight = st === en ? false : (st < en ? (cur >= st && cur < en) : (cur >= st || cur < en));
      tid = isNight
        ? (localStorage.getItem("tachyon_ui_theme_dark_id") || "default-dark")
        : (localStorage.getItem("tachyon_ui_theme_light_id") || "default-light");
    }
    var customList = [];
    try { customList = JSON.parse(localStorage.getItem("tachyon_ui_custom_themes") || "[]") || []; } catch (e) {}
    var matchedCustom = null;
    for (var i = 0; i < customList.length; i++) {
      if (customList[i] && customList[i].id === tid && customList[i].colors) { matchedCustom = customList[i]; break; }
    }
    var p = null;
    if (matchedCustom) {
      var c = matchedCustom.colors;
      p = [matchedCustom.scheme === "light" ? "light" : "dark", c.bg, c.surface, c.hover, c.elevated, c.accent, c.accentHover || c.accent, c.text, c.text2, c.text3, c.success, c.warn, c.danger];
    } else {
      p = PRESETS[tid] || PRESETS["default-dark"];
    }
    var r = document.documentElement;
    var s = r.style;
    var isLight = p[0] === "light";
    var surfaceRgb = hexRgb(p[2], isLight ? "255, 255, 255" : "20, 20, 22");
    var accentRgb = hexRgb(p[5], "10, 132, 255");
    var successRgb = hexRgb(p[10], "48, 209, 88");
    var warnRgb = hexRgb(p[11], "255, 159, 10");
    var dangerRgb = hexRgb(p[12], "255, 69, 58");
    var border = isLight ? "rgba(0, 0, 0, 0.10)" : "rgba(255, 255, 255, 0.08)";
    var borderStrong = isLight ? "rgba(0, 0, 0, 0.18)" : "rgba(255, 255, 255, 0.15)";
    var accentSoft = "rgba(" + accentRgb + ", " + (isLight ? "0.12" : "0.16") + ")";
    var accentRing = "rgba(" + accentRgb + ", " + (isLight ? "0.38" : "0.36") + ")";
    var successSoft = "rgba(" + successRgb + ", " + (isLight ? "0.11" : "0.13") + ")";
    var successBorder = "rgba(" + successRgb + ", " + (isLight ? "0.32" : "0.34") + ")";
    var warnSoft = "rgba(" + warnRgb + ", " + (isLight ? "0.11" : "0.13") + ")";
    var warnBorder = "rgba(" + warnRgb + ", " + (isLight ? "0.34" : "0.35") + ")";
    var dangerSoft = "rgba(" + dangerRgb + ", " + (isLight ? "0.10" : "0.13") + ")";
    var dangerBorder = "rgba(" + dangerRgb + ", " + (isLight ? "0.32" : "0.36") + ")";
    var vars = {
      "--color-scheme": isLight ? "light" : "dark",
      "--bg": p[1], "--surface": p[2], "--bg2": p[2], "--surface2": p[3], "--hover": p[3], "--elevated": p[4],
      "--accent": p[5], "--accent-hover": p[6], "--accent-fg": isLightColor(p[5]) ? "#0b0b0c" : "#ffffff",
      "--tachyon-theme-accent": p[5],
      "--text": p[7], "--text2": p[8], "--text3": p[9], "--muted": p[8],
      "--success": p[10], "--ok": p[10], "--warn": p[11], "--warning": p[11], "--danger": p[12],
      "--border": border, "--border-strong": borderStrong, "--border-hi": borderStrong,
      "--surface-glass": "rgba(" + surfaceRgb + ", " + (isLight ? "0.92" : "0.86") + ")",
      "--topbar-glass": "rgba(" + surfaceRgb + ", " + (isLight ? "0.96" : "0.94") + ")",
      "--accent-soft": accentSoft, "--accent-ring": accentRing,
      "--accent-text": p[6], "--accent-text-hover": isLight ? p[5] : p[6],
      "--success-soft": successSoft, "--success-border": successBorder,
      "--warn-soft": warnSoft, "--warn-border": warnBorder,
      "--danger-soft": dangerSoft, "--danger-border": dangerBorder,
      "--row-hover": isLight ? "rgba(0, 0, 0, 0.03)" : "rgba(255, 255, 255, 0.03)",
      "--bg-grid-stroke": isLight ? "rgba(0, 0, 0, 0.05)" : "rgba(255, 255, 255, 0.028)",
      "--modal-backdrop": isLight ? "rgba(15, 23, 42, 0.36)" : "rgba(0, 0, 0, 0.62)",
      "--shadow-card": isLight ? "0 2px 10px rgba(15, 23, 42, 0.06), inset 0 1px 0 rgba(255, 255, 255, 0.7)" : "inset 0 1px 0 rgba(255, 255, 255, 0.04)",
      "--shadow-popover": isLight ? "0 16px 40px rgba(15, 23, 42, 0.16)" : "0 18px 44px rgba(0, 0, 0, 0.62)",
      "--shadow-modal": isLight ? "0 24px 48px rgba(15, 23, 42, 0.18)" : "0 24px 48px rgba(0, 0, 0, 0.58)",
      "--background-color-high": p[2], "--background-color-medium": p[1], "--background-color-low": p[3],
      "--border-color-high": borderStrong, "--border-color-medium": border,
      "--border-color-low": isLight ? "rgba(0, 0, 0, 0.07)" : "rgba(255, 255, 255, 0.06)",
      "--text-color-high": p[7], "--text-color-medium": p[8], "--text-color-low": p[9],
      "--primary-color-high": p[5], "--primary-color-medium": p[5], "--primary-color-low": accentSoft,
      "--tachyon-text-primary": p[7], "--tachyon-bg-input": isLight ? p[3] : p[1],
      "--tachyon-accent": p[5], "--tachyon-accent-strong": p[6], "--tachyon-accent-soft": accentSoft, "--tachyon-accent-border": accentRing,
      "--tachyon-accent-text": p[6], "--tachyon-accent-text-hover": isLight ? p[5] : p[6],
      "--tachyon-success": p[10], "--tachyon-success-soft": successSoft, "--tachyon-success-border": successBorder,
      "--tachyon-warning": p[11], "--tachyon-warning-soft": warnSoft, "--tachyon-warning-border": warnBorder,
      "--tachyon-danger": p[12], "--tachyon-danger-soft": dangerSoft, "--tachyon-danger-border": dangerBorder
    };
    for (var k in vars) s.setProperty(k, vars[k]);
    var fsans = localStorage.getItem("tachyon_ui_font_sans") || "system";
    if (!FONT_SANS[fsans]) fsans = "system";
    var fmono = localStorage.getItem("tachyon_ui_font_mono") || "system";
    if (!FONT_MONO[fmono]) fmono = "system";
    var fsize = localStorage.getItem("tachyon_ui_font_size") || "normal";
    if (!FONT_SIZE[fsize]) fsize = "normal";
    s.setProperty("--sans", FONT_SANS[fsans]);
    s.setProperty("--mono", FONT_MONO[fmono]);
    s.setProperty("--tachyon-font-mono", FONT_MONO[fmono]);
    s.setProperty("--font-mono", FONT_MONO[fmono]);
    s.setProperty("--tachyon-font-size", FONT_SIZE[fsize]);
    r.setAttribute("data-tachyon-theme", tid);
    r.setAttribute("data-tachyon-theme-scheme", isLight ? "light" : "dark");
    r.setAttribute("data-darkmode", isLight ? "false" : "true");
    r.setAttribute("data-tachyon-font-sans", fsans);
    r.setAttribute("data-tachyon-font-mono", fmono);
    r.setAttribute("data-tachyon-font-size", fsize);
    r.setAttribute("data-tachyon-bg-animation", localStorage.getItem("tachyon_ui_bg_animation") === "false" ? "false" : "true");
  } catch (e) {}
})();
</script>"##;

const TACHYON_BG_LAYER_HTML: &str = r##"<div class="tachyon-bg-layer" aria-hidden="true">
    <svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" fill="none" xmlns="http://www.w3.org/2000/svg">
      <g stroke="var(--bg-grid-stroke, rgba(255,255,255,0.028))" stroke-width="1">
        <path d="M-100 140 C 420 40, 1080 280, 1700 90"/>
        <path d="M-100 290 C 480 190, 1020 420, 1700 240"/>
        <path d="M-100 450 C 520 370, 1080 550, 1700 420"/>
        <path d="M-100 620 C 460 520, 1120 710, 1700 580"/>
        <path d="M-100 780 C 540 680, 1060 840, 1700 740"/>
        <path d="M 180 -60 C 420 320, 880 580, 1480 960"/>
        <path d="M 640 -60 C 820 300, 1180 560, 1680 880"/>
      </g>
      <g stroke-width="1.5" stroke-linecap="round">
        <path class="tachyon-stream" stroke="var(--accent, #0a84ff)" stroke-opacity="0.55" d="M-100 140 C 420 40, 1080 280, 1700 90"/>
        <path class="tachyon-stream s2" stroke="var(--text, #f5f5f7)" stroke-opacity="0.32" d="M-100 290 C 480 190, 1020 420, 1700 240"/>
        <path class="tachyon-stream s3" stroke="var(--accent, #0a84ff)" stroke-opacity="0.62" d="M-100 450 C 520 370, 1080 550, 1700 420"/>
        <path class="tachyon-stream s4" stroke="var(--accent-hover, #409cff)" stroke-opacity="0.45" d="M-100 620 C 460 520, 1120 710, 1700 580"/>
        <path class="tachyon-stream s5" stroke="var(--text, #f5f5f7)" stroke-opacity="0.28" d="M-100 780 C 540 680, 1060 840, 1700 740"/>
        <path class="tachyon-stream s2" stroke="var(--accent, #0a84ff)" stroke-opacity="0.4" d="M 180 -60 C 420 320, 880 580, 1480 960"/>
        <path class="tachyon-stream s4" stroke="var(--accent, #0a84ff)" stroke-opacity="0.35" d="M 640 -60 C 820 300, 1180 560, 1680 880"/>
      </g>
    </svg>
  </div>"##;

pub fn serve_login_page(ui_lang: &str, auth_mode: &str) -> String {
    let is_en = ui_lang.trim().eq_ignore_ascii_case("en");
    let lang = if is_en { "en" } else { "ru" };
    let is_luci = auth_mode.trim().eq_ignore_ascii_case("luci");
    let version = crate::store::TACHYON_VERSION;
    let default_user = if is_luci { "root" } else { "" };
    let (
        subtitle,
        user_label,
        user_placeholder,
        pass_label,
        pass_placeholder,
        submit_label,
        hint_text,
        show_pass_title,
        err_invalid,
        err_rate_limit,
        err_network,
    ) = if is_en {
        (
            if is_luci {
                "Sign in with router credentials (LuCI)"
            } else {
                "Sign in to control panel"
            },
            "Username",
            "root",
            "Password",
            "Enter password",
            "Sign in",
            if is_luci {
                "Router (LuCI) username and password are used by default. You can set a separate panel password in Settings after signing in."
            } else {
                "Separate control panel username and password are active."
            },
            "Show or hide password",
            "Invalid username or password",
            "Too many failed sign-in attempts. Wait a minute and try again.",
            "Connection error while signing in",
        )
    } else {
        (
            if is_luci {
                "Вход по учётным данным роутера (LuCI)"
            } else {
                "Вход в панель управления"
            },
            "Логин",
            "root",
            "Пароль",
            "Введите пароль",
            "Войти",
            if is_luci {
                "По умолчанию используются логин и пароль роутера (LuCI). Отдельный пароль для панели можно задать в настройках после входа."
            } else {
                "Используется отдельный логин и пароль панели."
            },
            "Показать или скрыть пароль",
            "Неверный логин или пароль",
            "Слишком много неудачных попыток. Подождите минуту и повторите.",
            "Ошибка соединения при входе",
        )
    };
    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}" data-darkmode="true">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>Tachyon v{version}</title>
  <link rel="icon" type="image/svg+xml" href="/favicon.svg?v={version}">
  <style>
    :root {{
      --bg: #0b0b0c;
      --surface: #141416;
      --surface2: #1c1c1f;
      --hover: #1c1c1f;
      --elevated: #26262b;
      --border: rgba(255, 255, 255, 0.08);
      --border-strong: rgba(255, 255, 255, 0.15);
      --accent: #0a84ff;
      --accent-hover: #409cff;
      --accent-fg: #ffffff;
      --danger: #ff453a;
      --danger-soft: rgba(255, 69, 58, 0.13);
      --danger-border: rgba(255, 69, 58, 0.36);
      --text: #f5f5f7;
      --text2: #a1a1a6;
      --text3: #6e6e73;
      --muted: #a1a1a6;
      --surface-glass: rgba(20, 20, 22, 0.88);
      --accent-soft: rgba(10, 132, 255, 0.16);
      --accent-ring: rgba(10, 132, 255, 0.36);
      --bg-grid-stroke: rgba(255, 255, 255, 0.028);
      --shadow-modal: 0 24px 48px rgba(0, 0, 0, 0.58);
      --sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", "Inter", system-ui, sans-serif;
      --mono: "SF Mono", ui-monospace, "Cascadia Code", "JetBrains Mono", "Fira Code", Consolas, monospace;
      --tachyon-font-mono: var(--mono);
      --font-mono: var(--mono);
      --tachyon-font-size: 14px;
    }}
    * {{ box-sizing: border-box; }}
    html, body {{
      margin: 0;
      min-height: 100vh;
      min-height: 100dvh;
      background-color: var(--bg);
      color: var(--text);
      font-family: var(--sans);
      font-size: var(--tachyon-font-size, 14px);
      line-height: 1.5;
      -webkit-font-smoothing: antialiased;
    }}
    .tachyon-bg-layer {{ position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }}
    .tachyon-bg-layer svg {{ width: 100%; height: 100%; display: block; }}
    .tachyon-stream {{ stroke-dasharray: 80 620; animation: tachyon-flow 5.5s linear infinite; }}
    .tachyon-stream.s2 {{ stroke-dasharray: 50 540; animation-duration: 4.1s; animation-delay: -1.6s; }}
    .tachyon-stream.s3 {{ stroke-dasharray: 110 720; animation-duration: 6.8s; animation-delay: -3.2s; }}
    .tachyon-stream.s4 {{ stroke-dasharray: 40 480; animation-duration: 3.4s; animation-delay: -0.9s; }}
    .tachyon-stream.s5 {{ stroke-dasharray: 65 600; animation-duration: 4.9s; animation-delay: -2.4s; }}
    @keyframes tachyon-flow {{ from {{ stroke-dashoffset: 800; }} to {{ stroke-dashoffset: 0; }} }}
    .auth-shell {{
      position: relative;
      z-index: 1;
      min-height: 100vh;
      min-height: 100dvh;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: max(20px, env(safe-area-inset-top)) max(16px, env(safe-area-inset-right)) max(20px, env(safe-area-inset-bottom)) max(16px, env(safe-area-inset-left));
    }}
    .auth-card {{
      width: 100%;
      max-width: 400px;
      background: var(--surface-glass);
      backdrop-filter: blur(16px);
      -webkit-backdrop-filter: blur(16px);
      border: 1px solid var(--border-strong);
      border-radius: 14px;
      padding: 28px 24px 24px;
      box-shadow: 0 20px 48px rgba(0, 0, 0, 0.45);
    }}
    .auth-brand {{
      display: flex;
      align-items: center;
      gap: 12px;
      margin-bottom: 20px;
    }}
    .auth-brand__icon {{
      width: 40px;
      height: 40px;
      border-radius: 10px;
      background: var(--accent-soft);
      border: 1px solid var(--accent-ring);
      color: var(--accent);
      display: flex;
      align-items: center;
      justify-content: center;
      flex: none;
    }}
    .auth-brand__title {{
      margin: 0;
      font-size: 18px;
      font-weight: 650;
      letter-spacing: -0.02em;
      color: var(--text);
      display: flex;
      align-items: baseline;
      gap: 8px;
    }}
    .auth-brand__ver {{
      font-size: 12px;
      font-weight: 500;
      color: var(--text3);
      font-family: var(--mono);
    }}
    .auth-brand__sub {{
      margin: 2px 0 0;
      font-size: 13px;
      color: var(--text2);
    }}
    .auth-field {{ margin-bottom: 14px; }}
    .auth-label {{
      display: block;
      font-size: 12px;
      font-weight: 600;
      color: var(--text2);
      margin-bottom: 6px;
    }}
    .auth-input-wrap {{ position: relative; display: flex; align-items: center; }}
    .auth-input {{
      width: 100%;
      height: 40px;
      padding: 0 12px;
      border-radius: 8px;
      border: 1px solid var(--border-strong);
      background: var(--bg);
      color: var(--text);
      font-size: 14px;
      font-family: inherit;
      outline: none;
      transition: border-color 140ms ease, box-shadow 140ms ease;
    }}
    .auth-input--pass {{ padding-right: 40px; }}
    .auth-input:focus {{
      border-color: var(--accent);
      box-shadow: 0 0 0 3px var(--accent-soft);
    }}
    @media (max-width: 640px) {{
      .auth-input {{
        font-size: 16px;
      }}
    }}
    .auth-eye {{
      position: absolute;
      right: 6px;
      width: 30px;
      height: 30px;
      border: 0;
      border-radius: 6px;
      background: transparent;
      color: var(--text3);
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      justify-content: center;
    }}
    .auth-eye:hover {{ color: var(--text); background: var(--hover); }}
    .auth-error {{
      display: none;
      margin: 0 0 14px;
      padding: 9px 12px;
      border-radius: 8px;
      border: 1px solid var(--danger-border, rgba(255, 69, 58, 0.36));
      background: var(--danger-soft, rgba(255, 69, 58, 0.13));
      color: var(--danger);
      font-size: 13px;
      line-height: 1.4;
    }}
    .auth-error.is-visible {{ display: block; }}
    .auth-btn {{
      width: 100%;
      height: 40px;
      border: 0;
      border-radius: 8px;
      background: var(--accent);
      color: var(--accent-fg, #ffffff);
      font-size: 14px;
      font-weight: 600;
      font-family: inherit;
      cursor: pointer;
      transition: background 140ms ease, opacity 140ms ease;
    }}
    .auth-btn:hover {{ background: var(--accent-hover); }}
    .auth-btn:disabled {{ opacity: 0.6; cursor: wait; }}
    .auth-hint {{
      margin: 14px 0 0;
      font-size: 12px;
      line-height: 1.45;
      color: var(--text3);
    }}
  </style>
  {EARLY_THEME_APPLY_SCRIPT}
</head>
<body>
  {TACHYON_BG_LAYER_HTML}
  <main class="auth-shell">
    <section class="auth-card" aria-labelledby="tachyon-login-title">
      <div class="auth-brand">
        <div class="auth-brand__icon">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2 3 14h9l-1 8 10-12h-9l1-8z"/></svg>
        </div>
        <div>
          <h1 id="tachyon-login-title" class="auth-brand__title">Tachyon <span class="auth-brand__ver">v{version}</span></h1>
          <p class="auth-brand__sub">{subtitle}</p>
        </div>
      </div>
      <form id="tachyon-login-form" novalidate>
        <div class="auth-field">
          <label class="auth-label" for="tachyon-login-user">{user_label}</label>
          <input class="auth-input" id="tachyon-login-user" name="username" type="text" autocomplete="username" value="{default_user}" placeholder="{user_placeholder}" required>
        </div>
        <div class="auth-field">
          <label class="auth-label" for="tachyon-login-pass">{pass_label}</label>
          <div class="auth-input-wrap">
            <input class="auth-input auth-input--pass" id="tachyon-login-pass" name="password" type="password" autocomplete="current-password" placeholder="{pass_placeholder}">
            <button type="button" class="auth-eye" id="tachyon-login-eye" title="{show_pass_title}" aria-label="{show_pass_title}">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></svg>
            </button>
          </div>
        </div>
        <div id="tachyon-login-err" class="auth-error" role="alert"></div>
        <button type="submit" id="tachyon-login-btn" class="auth-btn">{submit_label}</button>
        <p class="auth-hint">{hint_text}</p>
      </form>
    </section>
  </main>
  <script>
  (function() {{
    var form = document.getElementById('tachyon-login-form');
    var userEl = document.getElementById('tachyon-login-user');
    var passEl = document.getElementById('tachyon-login-pass');
    var eyeEl = document.getElementById('tachyon-login-eye');
    var errEl = document.getElementById('tachyon-login-err');
    var btnEl = document.getElementById('tachyon-login-btn');
    if (eyeEl && passEl) {{
      eyeEl.addEventListener('click', function() {{
        passEl.type = passEl.type === 'password' ? 'text' : 'password';
      }});
    }}
    function showErr(msg) {{
      if (!errEl) return;
      errEl.textContent = msg;
      errEl.classList.add('is-visible');
    }}
    if (form) {{
      form.addEventListener('submit', function(ev) {{
        ev.preventDefault();
        if (errEl) errEl.classList.remove('is-visible');
        if (btnEl) btnEl.disabled = true;
        fetch('/api/login', {{
          method: 'POST',
          credentials: 'same-origin',
          headers: {{ 'Content-Type': 'application/json' }},
          body: JSON.stringify({{
            username: userEl ? userEl.value.trim() : '',
            password: passEl ? passEl.value : ''
          }})
        }}).then(function(res) {{
          if (res.ok) {{
            window.location.reload();
            return;
          }}
          if (res.status === 429) {{
            showErr({err_rate_limit_json});
          }} else {{
            showErr({err_invalid_json});
          }}
        }}).catch(function() {{
          showErr({err_network_json});
        }}).finally(function() {{
          if (btnEl) btnEl.disabled = false;
        }});
      }});
    }}
    if (passEl && userEl && userEl.value) passEl.focus();
    else if (userEl) userEl.focus();
  }})();
  </script>
</body>
</html>"##,
        err_rate_limit_json = serde_json::to_string(err_rate_limit).unwrap_or_default(),
        err_invalid_json = serde_json::to_string(err_invalid).unwrap_or_default(),
        err_network_json = serde_json::to_string(err_network).unwrap_or_default(),
    )
}

pub fn serve_luci_shell(subview: Option<&str>, ui_lang: &str) -> String {
    let lang = if ui_lang.trim().eq_ignore_ascii_case("en") {
        "en"
    } else {
        "ru"
    };
    let sub_segments = sanitize_luci_subview_segments(subview);
    let mut req_parts = vec![
        "\"admin\"".to_string(),
        "\"services\"".to_string(),
        "\"tachyon\"".to_string(),
    ];
    for seg in &sub_segments {
        req_parts.push(format!("\"{seg}\""));
    }
    let req_path_json = format!("[{}]", req_parts.join(", "));
    let pathinfo = if sub_segments.is_empty() {
        "/admin/services/tachyon".to_string()
    } else {
        format!("/admin/services/tachyon/{}", sub_segments.join("/"))
    };

    let p = crate::platform::paths();
    let rev = file_mtime_ns(&p.www_dir.join("resources/view/tachyon/main.js"))
        .max(file_mtime_ns(Path::new(
            "/tmp/tachyon-rs/www/luci-static/resources/view/tachyon/main.js",
        )))
        .max(file_mtime_ns(Path::new(
            "/www/luci-static/resources/view/tachyon/main.js",
        )))
        .max(file_mtime_ns(Path::new(
            "luci-app-tachyon/htdocs/luci-static/resources/view/tachyon/main.js",
        )))
        .max(1);

    let version = crate::store::TACHYON_VERSION;
    let en_reset = if lang == "en" {
        "<script>window.TR = {}; window.TR_RAW = {};</script>"
    } else {
        ""
    };
    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}" data-darkmode="true">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>Tachyon v{version}</title>
  <link rel="icon" type="image/svg+xml" href="/favicon.svg?v={version}">
  <link rel="stylesheet" href="/luci-static/bootstrap/cascade.css?v={rev}">
  <link rel="stylesheet" media="only screen and (max-width: 854px)" href="/luci-static/bootstrap/mobile.css?v={rev}">
  <link rel="preload" href="/luci-static/resources/view/tachyon/tachyon.js?v={rev}" as="script">
  <link rel="preload" href="/luci-static/resources/view/tachyon/main.js?v={rev}" as="script">
  <style>
    :root {{
      --bg: #0b0b0c;
      --surface: #141416;
      --surface2: #1c1c1f;
      --hover: #1c1c1f;
      --elevated: #26262b;
      --border: rgba(255, 255, 255, 0.08);
      --border-strong: rgba(255, 255, 255, 0.15);
      --accent: #0a84ff;
      --accent-hover: #409cff;
      --accent-fg: #ffffff;
      --accent-text: #409cff;
      --accent-text-hover: #409cff;
      --danger: #ff453a;
      --danger-soft: rgba(255, 69, 58, 0.13);
      --danger-border: rgba(255, 69, 58, 0.36);
      --success: #30d158;
      --ok: #30d158;
      --success-soft: rgba(48, 209, 88, 0.13);
      --success-border: rgba(48, 209, 88, 0.34);
      --warn: #ff9f0a;
      --warning: #ff9f0a;
      --warn-soft: rgba(255, 159, 10, 0.13);
      --warn-border: rgba(255, 159, 10, 0.35);
      --text: #f5f5f7;
      --text2: #a1a1a6;
      --text3: #6e6e73;
      --muted: #a1a1a6;
      --bg2: #141416;
      --border-hi: rgba(255, 255, 255, 0.15);
      --surface-glass: rgba(20, 20, 22, 0.86);
      --topbar-glass: rgba(20, 20, 22, 0.94);
      --accent-soft: rgba(10, 132, 255, 0.16);
      --accent-ring: rgba(10, 132, 255, 0.36);
      --row-hover: rgba(255, 255, 255, 0.03);
      --bg-grid-stroke: rgba(255, 255, 255, 0.028);
      --modal-backdrop: rgba(0, 0, 0, 0.62);
      --shadow-card: inset 0 1px 0 rgba(255, 255, 255, 0.04);
      --shadow-popover: 0 18px 44px rgba(0, 0, 0, 0.62);
      --shadow-modal: 0 24px 48px rgba(0, 0, 0, 0.58);
      --color-scheme: dark;
      --mono: "SF Mono", ui-monospace, "Cascadia Code", "JetBrains Mono", "Fira Code", Consolas, monospace;
      --tachyon-font-mono: var(--mono);
      --font-mono: var(--mono);
      --sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", "Inter", system-ui, sans-serif;
      --tachyon-font-size: 14px;
      --r-card: 12px;
      --r-btn: 8px;
      --r-xs: 6px;
      --spring: cubic-bezier(0.22, 1, 0.36, 1);
      --transition: 160ms var(--spring);
    }}
    :root,
    html,
    body,
    html[data-darkmode="true"],
    html[data-darkmode="false"] {{
      --tachyon-theme-accent: var(--accent);
      --primary-color-high: var(--accent);
      --primary-color-medium: var(--accent);
      --primary-color-low: var(--accent-soft);
      --background-color-high: var(--surface);
      --background-color-medium: var(--bg);
      --background-color-low: var(--hover);
      --border-color-high: var(--border-strong);
      --border-color-medium: var(--border);
      --border-color-low: rgba(255, 255, 255, 0.06);
      --text-color-high: var(--text);
      --text-color-medium: var(--text2);
      --text-color-low: var(--text3);
      color-scheme: var(--color-scheme, dark);
    }}
    html, body {{
      background-color: var(--bg) !important;
      color: var(--text) !important;
      font-family: var(--sans) !important;
      font-size: var(--tachyon-font-size, 14px);
      line-height: 1.5;
      -webkit-font-smoothing: antialiased;
      font-optical-sizing: auto;
      min-height: 100vh;
      max-width: 100%;
      overflow-x: clip;
      margin: 0;
    }}
    #maincontent.container {{
      position: relative;
      z-index: 1;
      max-width: 100% !important;
      width: 100% !important;
      margin: 0 !important;
      padding: 8px 14px 24px !important;
      box-sizing: border-box !important;
    }}
    @media (max-width: 640px) {{
      #maincontent.container {{
        padding: 4px 6px 20px !important;
      }}
    }}
    /* Completely hide legacy LuCI bottom page-actions, top banners, and UCI indicators (preserve modal footers) */
    #view > .cbi-page-actions,
    #cbi-tachyon ~ .cbi-page-actions,
    .cbi-page-actions:not(.modal .cbi-page-actions),
    #indicators,
    #unsaved-changes,
    #uci-apply-status,
    #maincontent > .alert-message,
    #view > .alert-message,
    .uci-change-list,
    .uci-change-legend,
    body > header,
    body > footer {{
      display: none !important;
    }}
    .toast-container {{
      position: fixed !important;
      bottom: 24px !important;
      right: 24px !important;
      z-index: 2147483647 !important;
      display: flex !important;
      flex-direction: column !important;
      gap: 8px !important;
      pointer-events: none !important;
    }}
    @media (max-width: 640px) {{
      .toast-container {{
        left: 12px !important;
        right: 12px !important;
        bottom: max(14px, env(safe-area-inset-bottom)) !important;
        max-width: calc(100vw - 24px) !important;
      }}
    }}
    .toast {{
      pointer-events: auto !important;
      background: var(--topbar-glass, rgba(22, 22, 26, 0.96)) !important;
      border: 1px solid var(--border-strong, rgba(255, 255, 255, 0.14)) !important;
      border-radius: 10px !important;
      padding: 10px 14px !important;
      font-size: 13px !important;
      font-weight: 500 !important;
      color: var(--text, #f5f5f7) !important;
      box-shadow: 0 12px 32px rgba(0, 0, 0, 0.55) !important;
      display: inline-flex !important;
      align-items: center !important;
      gap: 8px !important;
    }}
    .tachyon-boot-loader {{
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: 14px;
      min-height: 72vh;
      color: var(--text2);
      font-size: 13px;
      font-weight: 500;
      letter-spacing: -0.01em;
      animation: tachyonBootFadeIn 0.18s ease-out;
    }}
    .tachyon-boot-loader__ring {{
      width: 44px;
      height: 44px;
      border-radius: 12px;
      background: var(--surface);
      border: 1px solid var(--accent-ring, rgba(10, 132, 255, 0.35));
      box-shadow: 0 8px 28px rgba(0, 0, 0, 0.25);
      display: flex;
      align-items: center;
      justify-content: center;
      color: var(--accent);
    }}
    .tachyon-boot-loader__ring svg {{
      animation: tachyonBoltPulse 1.4s ease-in-out infinite;
    }}
    @keyframes tachyonBoltPulse {{
      0%, 100% {{ transform: scale(1); opacity: 0.9; }}
      50% {{ transform: scale(1.08); opacity: 1; }}
    }}
    @keyframes tachyonBootFadeIn {{
      from {{ opacity: 0; transform: translateY(4px); }}
      to {{ opacity: 1; transform: translateY(0); }}
    }}
    .tachyon-bg-layer {{
      position: fixed;
      inset: 0;
      pointer-events: none;
      z-index: 0;
      overflow: hidden;
    }}
    .tachyon-bg-layer svg {{
      width: 100%;
      height: 100%;
      display: block;
    }}
    .tachyon-stream {{
      stroke-dasharray: 80 620;
      animation: tachyon-flow 5.5s linear infinite;
    }}
    .tachyon-stream.s2 {{
      stroke-dasharray: 50 540;
      animation-duration: 4.1s;
      animation-delay: -1.6s;
    }}
    .tachyon-stream.s3 {{
      stroke-dasharray: 110 720;
      animation-duration: 6.8s;
      animation-delay: -3.2s;
    }}
    .tachyon-stream.s4 {{
      stroke-dasharray: 40 480;
      animation-duration: 3.4s;
      animation-delay: -0.9s;
    }}
    .tachyon-stream.s5 {{
      stroke-dasharray: 65 600;
      animation-duration: 4.9s;
      animation-delay: -2.4s;
    }}
    @keyframes tachyon-flow {{
      from {{ stroke-dashoffset: 800; }}
      to {{ stroke-dashoffset: 0; }}
    }}
    @media (prefers-reduced-motion: reduce) {{
      .tachyon-stream {{ animation: none !important; }}
    }}
  </style>
  {EARLY_THEME_APPLY_SCRIPT}
  <script src="/cgi-bin/luci/admin/translations/{lang}?v={rev}"></script>
  {en_reset}
  <script src="/luci-static/resources/cbi.js?v={rev}"></script>
  <script>
    if (window.TR_RAW && typeof sfh === 'function') {{
      window.TR = window.TR || {{}};
      for (const [k, v] of Object.entries(window.TR_RAW)) {{
        if (v) window.TR[sfh(trimws(k))] = v;
      }}
    }}
  </script>
  <script src="/luci-static/resources/luci.js?v={rev}"></script>
  <script>
    L = new LuCI({{
      media: "/luci-static/bootstrap",
      resource: "/luci-static/resources",
      scriptname: "/cgi-bin/luci",
      pathinfo: "{pathinfo}",
      lang: "{lang}",
      documentroot: "/www",
      requestpath: {req_path_json},
      dispatchpath: {req_path_json},
      pollinterval: 5,
      ubuspath: "/ubus/",
      sessionid: "00000000000000000000000000000000",
      token: "00000000000000000000000000000000",
      nodespec: {{
        satisfied: true,
        readonly: false,
        action: {{ type: "view", path: "tachyon/tachyon" }}
      }},
      apply_rollback: 90,
      apply_holdoff: 4,
      apply_timeout: 5,
      apply_display: 1.5,
      rollback_token: "00000000000000000000000000000000"
    }});
    if (!Object.isFrozen(L)) {{
      L.env = L.env || {{}};
      if (!Object.isFrozen(L.env)) {{
        L.env.lang = "{lang}";
      }}
    }}
  </script>
</head>
<body class="lang_{lang}" data-page="admin-services-tachyon">
  {TACHYON_BG_LAYER_HTML}
  <header style="display:none">
    <a class="brand" href="/">OpenWrt</a>
    <ul class="nav" id="topmenu" style="display:none"></ul>
    <div id="indicators" class="pull-right"></div>
  </header>
  <div id="maincontent" class="container">
    <div id="tabmenu" style="display:none"></div>
    <div id="view">
      <div class="tachyon-boot-loader">
        <div class="tachyon-boot-loader__ring">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M13 2 3 14h9l-1 8 10-12h-9l1-8z"/>
          </svg>
        </div>
        <span>Tachyon</span>
      </div>
      <script>
        L.require('ui').then(function(ui) {{
          if (ui && ui.changes) {{
            ui.changes.changes = {{}};
            ui.changes.setIndicator = function() {{}};
            ui.changes.displayStatus = function() {{}};
            ui.changes.confirm = function() {{ return Promise.resolve(); }};
            ui.changes.apply = function() {{
              return fetch('/cgi-bin/luci/admin/uci/apply_unchecked', {{ method: 'POST' }}).then(function(res) {{
                if (res.ok) return;
                return res.json().catch(function() {{ return null; }}).then(function(body) {{
                  throw new Error((body && body.error) || ('HTTP ' + res.status));
                }});
              }});
            }};
          }}
          ui.instantiateView('tachyon/tachyon');
        }});
      </script>
    </div>
  </div>
</body>
</html>"##
    )
}

fn load_tachyon_ru_po_from_disk() -> String {
    let p = crate::platform::paths();
    let candidates = [
        p.share_dir.join("tachyon.ru.po"),
        p.share_dir.join("locales/tachyon.ru.po"),
        PathBuf::from("/tmp/tachyon-rs/fe-app-tachyon/locales/tachyon.ru.po"),
        PathBuf::from("/usr/share/tachyon/tachyon.ru.po"),
        PathBuf::from("fe-app-tachyon/locales/tachyon.ru.po"),
        PathBuf::from("luci-app-tachyon/po/ru/tachyon.po"),
    ];
    for path in &candidates {
        if let Ok(raw) = std::fs::read_to_string(path)
            && !raw.is_empty()
        {
            return raw;
        }
    }
    String::new()
}

/// Return ETag for compiled JavaScript dictionary (`tachyon.ru.po` or empty English map).
pub fn translations_etag(lang: &str) -> &'static str {
    if !lang.trim().to_ascii_lowercase().starts_with("ru") {
        return "\"po-en-empty\"";
    }
    TRANSLATIONS_RU_ETAG.get_or_init(|| {
        use sha2::{Digest, Sha256};
        let js = serve_translations_js("ru");
        let mut h = Sha256::new();
        h.update(js.as_bytes());
        let digest = h.finalize();
        format!(
            "\"po-{:x}-{}\"",
            js.len(),
            &crypto_gen::bytes_to_hex(&digest)[..12]
        )
    })
}

/// Return compiled JavaScript dictionary (`window.TR_RAW` + `window.TR`) from `i18n_ru.js` or `tachyon.ru.po`.
pub fn serve_translations_js(lang: &str) -> &'static str {
    if !lang.trim().to_ascii_lowercase().starts_with("ru") {
        return "window.TR = {}; window.TR_RAW = {};\n";
    }
    TRANSLATIONS_RU_JS.get_or_init(|| {
        let p = crate::platform::paths();
        let precompiled_candidates = [
            p.www_dir.join("resources/view/tachyon/i18n_ru.js"),
            PathBuf::from("/www/luci-static/resources/view/tachyon/i18n_ru.js"),
            PathBuf::from("/tmp/tachyon-rs/www/luci-static/resources/view/tachyon/i18n_ru.js"),
            PathBuf::from("luci-app-tachyon/htdocs/luci-static/resources/view/tachyon/i18n_ru.js"),
        ];
        for precompiled in &precompiled_candidates {
            if let Ok(js) = std::fs::read_to_string(precompiled)
                && !js.is_empty()
            {
                return js;
            }
        }
        let po_raw = load_tachyon_ru_po_from_disk();
        let mut out = String::with_capacity(po_raw.len() / 2 + 256);
        out.push_str("window.TR = window.TR || {}; window.TR_RAW = {");
        stream_po_to_json_entries(&po_raw, &mut out);
        out.push_str(
            "}; if (typeof sfh === 'function' && typeof trimws === 'function') { \
               for (const [k, v] of Object.entries(window.TR_RAW)) { \
                 if (v) window.TR[sfh(trimws(k))] = v; \
               } \
             }\n",
        );
        out.shrink_to_fit();
        out
    })
}

fn append_json_escaped(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn stream_po_to_json_entries(po_text: &str, out: &mut String) {
    let mut cur_id = String::with_capacity(128);
    let mut cur_str = String::with_capacity(128);
    let mut mode = 0u8; // 0 = none, 1 = msgid, 2 = msgstr
    let mut first = true;

    let flush = |id: &mut String, val: &mut String, dst: &mut String, is_first: &mut bool| {
        if !id.is_empty() && !val.is_empty() {
            if !*is_first {
                dst.push(',');
            }
            *is_first = false;
            append_json_escaped(dst, id);
            dst.push(':');
            append_json_escaped(dst, val);
        }
        id.clear();
        val.clear();
    };

    for raw_line in po_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            if line.is_empty() && mode == 2 {
                flush(&mut cur_id, &mut cur_str, out, &mut first);
                mode = 0;
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("msgid ") {
            if mode == 2 {
                flush(&mut cur_id, &mut cur_str, out, &mut first);
            }
            cur_id.clear();
            unquote_po_into(rest.trim(), &mut cur_id);
            cur_str.clear();
            mode = 1;
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            cur_str.clear();
            unquote_po_into(rest.trim(), &mut cur_str);
            mode = 2;
        } else if line.starts_with('"') && line.ends_with('"') {
            if mode == 1 {
                unquote_po_into(line, &mut cur_id);
            } else if mode == 2 {
                unquote_po_into(line, &mut cur_str);
            }
        }
    }
    if mode == 2 {
        flush(&mut cur_id, &mut cur_str, out, &mut first);
    }
}

fn unquote_po_into(s: &str, out: &mut String) {
    let inner = s
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(s);
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
}

/// Resolve a static asset under `/luci-static/<rel_path>` inside explicit root directories.
fn resolve_static_asset_in_roots(
    rel_path: &str,
    roots: &[PathBuf],
) -> Option<(PathBuf, &'static str, u64, String)> {
    let clean = rel_path
        .split('?')
        .next()
        .unwrap_or(rel_path)
        .trim_start_matches('/');
    if clean.is_empty() || clean.contains("..") || clean.contains('\\') {
        return None;
    }

    for root in roots {
        let candidate = root.join(clean);
        if let Ok(meta) = std::fs::metadata(&candidate)
            && meta.is_file()
        {
            let size = meta.len();
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            let mime = guess_mime_type(clean);
            let etag = format!("\"{mtime:x}-{size:x}\"");
            return Some((candidate, mime, size, etag));
        }
    }
    None
}

/// Resolve a static asset under `/luci-static/<rel_path>` on disk without caching megabytes in heap.
/// Returns `(file_path, mime_type, size_bytes, etag)`.
pub fn resolve_static_asset(rel_path: &str) -> Option<(PathBuf, &'static str, u64, String)> {
    let p = crate::platform::paths();
    let roots = [
        p.www_dir.clone(),
        p.share_dir.join("www/luci-static"),
        PathBuf::from("/www/luci-static"),
        p.runtime_tmpfs_dir.join("www/luci-static"),
        PathBuf::from("/tmp/tachyon-rs/www/luci-static"),
        PathBuf::from("luci-app-tachyon/htdocs/luci-static"),
    ];
    resolve_static_asset_in_roots(rel_path, &roots)
}

fn guess_mime_type(path: &str) -> &'static str {
    if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".ico") {
        "image/x-icon"
    } else if path.ends_with(".woff2") {
        "font/woff2"
    } else if path.ends_with(".woff") {
        "font/woff"
    } else if path.ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "application/octet-stream"
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_luci_subview_rejects_unsafe_paths() {
        assert_eq!(sanitize_luci_subview(Some("sections")), Some("sections"));
        assert_eq!(sanitize_luci_subview(Some("foo\\"];alert(1);//")), None);
        assert_eq!(sanitize_luci_subview(Some("../etc/passwd")), None);
    }

    #[test]
    fn static_asset_resolution_is_root_scoped_and_rejects_traversal() {
        let dir = std::env::temp_dir().join(format!(
            "tachyon_ui_asset_{}_{}",
            std::process::id(),
            crate::crypto_gen::generate_hex(4)
        ));
        let asset_dir = dir.join("resources/view/tachyon");
        std::fs::create_dir_all(&asset_dir).unwrap();
        std::fs::write(asset_dir.join("main.js"), "console.log('ok');").unwrap();

        let roots = [dir.clone()];
        let resolved = resolve_static_asset_in_roots(
            "resources/view/tachyon/main.js?v=123",
            &roots,
        )
        .expect("asset must resolve inside the supplied root");
        assert_eq!(resolved.0, asset_dir.join("main.js"));
        assert_eq!(resolved.1, "application/javascript; charset=utf-8");
        assert!(resolved.2 > 0);
        assert!(resolve_static_asset_in_roots("../etc/passwd", &roots).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
