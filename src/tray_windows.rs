//! Custom dark popup UI (no native menu), shown from tray icon right-click.
//! The headset-command cheat sheet is a second, separate popup that slides in
//! from the left, so the main card never has to grow downward.

use crate::{
    Status, Tone, autostart, combo_labels, icon, poll_loop,
    state::{self, Lang},
};
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DT_CENTER, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DeleteDC,
    DeleteObject,
    DrawTextW, Ellipse, EndPaint, FillRect, GetStockObject, HBRUSH, HDC, HFONT, HGDIOBJ,
    InvalidateRect, NULL_PEN, PAINTSTRUCT, PS_SOLID, RoundRect, SRCCOPY, SelectObject, SetBkMode,
    SetTextColor, TRANSPARENT, UpdateWindow,
};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowRect, HWND_TOPMOST, IDC_ARROW, IsWindowVisible, KillTimer, LWA_ALPHA,
    LoadCursorW, MSG, PostQuitMessage, RegisterClassW, SPI_GETWORKAREA, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow,
    SetLayeredWindowAttributes, SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW,
    TranslateMessage, WM_ACTIVATE, WM_CLOSE, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, SW_SHOWNORMAL,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;

const TIMER_STATUS: usize = 1;
const TIMER_ANIM: usize = 2;
const TIMER_PANEL: usize = 3;
const TIMER_TOAST: usize = 4;

const ID_REFRESH: i32 = 100;
const ID_AUTOSTART: i32 = 101;
const ID_COMBOS: i32 = 102;
const ID_LANG: i32 = 103;
const ID_QUIT: i32 = 104;
const ID_NOTIFY: i32 = 105;
const ID_DONATE: i32 = 106;
const BUTTON_COUNT: usize = 7;
const BUTTON_IDS: [i32; BUTTON_COUNT] =
    [ID_REFRESH, ID_AUTOSTART, ID_COMBOS, ID_LANG, ID_NOTIFY, ID_QUIT, ID_DONATE];

const W: i32 = 268;
const H: i32 = 256;
const PW: i32 = 244;
const PANEL_GAP: i32 = 8;

const TW: i32 = 300;
const TH: i32 = 72;
const TOAST_HOLD: f32 = 5.0;
const TOAST_FADE: f32 = 0.18;

const TIP_W: i32 = 250;
const TIP_H: i32 = 30;
const TIP_DELAY: f32 = 0.45;

const CLEARTYPE: u32 = 5;
const BG: u32 = 0x0012_1010; // rgb(16,16,18)
const GREEN: u32 = 0x0084_DC60; // rgb(96,220,132)
const RED: u32 = 0x0060_68FF; // rgb(255,104,96)

#[derive(Clone)]
struct UiState {
    percent: Option<u8>,
    line1: String,
    line2: String,
    line3: String,
    millivolts: String,
    tooltip: String,
    /// Additional tooltip detail shown on the tray icon hover: percentage + time left / to full.
    tooltip_sub: String,
    tone: Tone,
    autostart: bool,
    notify_low: bool,
    combos_open: bool,
    lang: Lang,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            percent: None,
            line1: String::new(),
            line2: String::new(),
            line3: String::new(),
            millivolts: String::new(),
            tooltip: "G435".into(),
            tooltip_sub: String::new(),
            tone: Tone::Normal,
            autostart: false,
            notify_low: true,
            combos_open: false,
            lang: Lang::En,
        }
    }
}

static STATE: Mutex<Option<UiState>> = Mutex::new(None);
static HOVER: Mutex<Option<i32>> = Mutex::new(None);
static HOVER_LEVEL: Mutex<[f32; BUTTON_COUNT]> = Mutex::new([0.0; BUTTON_COUNT]);
static SHOW_REQUESTED: AtomicBool = AtomicBool::new(false);
static REFRESH_REQUESTED: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(true);
/// Timestamp (ms) of the last automatic hide, used to ignore the show request
/// produced by the very click that closed the popup.
static LAST_HIDE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static STATUS_RX: Mutex<Option<mpsc::Receiver<Status>>> = Mutex::new(None);
static LAST_STATUS: Mutex<Option<Status>> = Mutex::new(None);
static PANEL: AtomicIsize = AtomicIsize::new(0);
static MAIN_ANIM: Mutex<Option<SlideAnim>> = Mutex::new(None);
static PANEL_ANIM: Mutex<Option<SlideAnim>> = Mutex::new(None);
static TIP: AtomicIsize = AtomicIsize::new(0);
static TIP_TEXT: Mutex<String> = Mutex::new(String::new());
static TIP_PENDING: Mutex<Option<(i32, Instant)>> = Mutex::new(None);
static TOAST: AtomicIsize = AtomicIsize::new(0);
static TOAST_ANIM: Mutex<Option<ToastAnim>> = Mutex::new(None);
static TOAST_HOVER: AtomicBool = AtomicBool::new(false);
static TOAST_TEXT: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));
/// Last tone we painted, so the low-battery toast fires only on the
/// transition into the red state instead of on every refresh.
static LAST_TONE: Mutex<Option<Tone>> = Mutex::new(None);
static mut TRAY: Option<tray_icon::TrayIcon> = None;

struct SlideAnim {
    start: Instant,
    from_x: i32,
    from_y: i32,
    to_x: i32,
    to_y: i32,
}

struct ToastAnim {
    start: Instant,
    x: i32,
    y: i32,
}

fn with_state<T>(f: impl FnOnce(&UiState) -> T) -> T {
    let g = STATE.lock().unwrap();
    f(g.as_ref().unwrap())
}
fn with_state_mut<T>(f: impl FnOnce(&mut UiState) -> T) -> T {
    let mut g = STATE.lock().unwrap();
    f(g.as_mut().unwrap())
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn make_icon(percent: Option<u8>, tone: Tone) -> Icon {
    let color = match tone {
        Tone::Charging => [120, 230, 150],
        Tone::Low => [255, 110, 100],
        Tone::Normal => [255, 255, 255],
    };
    Icon::from_rgba(icon::render_colored(64, percent, color), 64, 64).expect("valid icon size")
}

fn dpi_scale(hwnd: HWND) -> f32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd) as f32;
        let dpi = if dpi > 0.0 {
            dpi
        } else {
            GetDpiForSystem() as f32
        };
        (dpi / 96.0).max(1.0)
    }
}

#[derive(Clone, Copy)]
struct Btn {
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    toggle: bool,
}

fn tr(lang: Lang, en: &'static str, ru: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

fn buttons() -> [Btn; BUTTON_COUNT] {
    [
        Btn { id: ID_REFRESH, x: 12, y: 112, w: 118, h: 28, toggle: false },
        Btn { id: ID_AUTOSTART, x: 138, y: 112, w: 118, h: 28, toggle: true },
        Btn { id: ID_COMBOS, x: 12, y: 146, w: 118, h: 28, toggle: true },
        Btn { id: ID_LANG, x: 138, y: 146, w: 118, h: 28, toggle: false },
        Btn { id: ID_NOTIFY, x: 12, y: 180, w: 110, h: 28, toggle: true },
        Btn { id: ID_QUIT, x: 134, y: 180, w: 110, h: 28, toggle: false },
        Btn { id: ID_DONATE, x: 12, y: 216, w: 232, h: 28, toggle: false },
    ]
}

fn point_in(px: i32, py: i32, b: Btn) -> bool {
    px >= b.x && px < b.x + b.w && py >= b.y && py < b.y + b.h
}

unsafe fn text(
    hdc: HDC,
    s: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
    color: u32,
    align: u32,
) {
    unsafe {
        let old = SelectObject(hdc, font as HGDIOBJ);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, color);
        let mut rc = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let mut wide = to_wide(s);
        DrawTextW(hdc, wide.as_mut_ptr(), -1, &mut rc as *mut RECT, align | DT_VCENTER | DT_SINGLELINE);
        SelectObject(hdc, old);
    }
}

fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn lerp(a: i32, b: i32, t: f32) -> i32 {
    (a as f32 + (b - a) as f32 * t).round() as i32
}

fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        ((ca + (cb - ca) * t).round() as u32) << shift
    };
    ch(0) | ch(8) | ch(16)
}

fn apply_status(status: Status) {
    let (lang, pct) = with_state(|s| (s.lang, status.percent()));
    let ui = status.ui(lang);
    *LAST_STATUS.lock().unwrap() = Some(status);
    with_state_mut(|s| {
        s.percent = pct;
        s.line1 = ui.line1.clone();
        s.line2 = ui.line2.clone();
        s.line3 = ui.line3.clone();
        s.millivolts = ui.millivolts.clone();
        s.tooltip = ui.tooltip.clone();
        s.tooltip_sub = format!("{} — {}", pct.map_or("--%".into(), |v| format!("{v}%")), ui.line2);
        s.tone = ui.tone;
    });
    unsafe {
        let tray_ptr = std::ptr::addr_of_mut!(TRAY);
        if let Some(t) = (*tray_ptr).as_mut() {
            let _ = t.set_icon(Some(make_icon(pct, ui.tone)));
            let tip = with_state(|s| format!("🎧 G435\n{}", s.tooltip_sub));
            let _ = t.set_tooltip(Some(tip));
        }
    }
    let tone = ui.tone;
    let notify = with_state(|s| s.notify_low);
    let prev_tone = *LAST_TONE.lock().unwrap();
    *LAST_TONE.lock().unwrap() = Some(tone);
    if notify && tone == Tone::Low && prev_tone != Some(Tone::Low) {
        unsafe {
            show_toast();
        }
    }
    DIRTY.store(true, Ordering::SeqCst);
}

unsafe fn paint(hwnd: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);

        let mut cr: RECT = zeroed();
        GetClientRect(hwnd, &mut cr);
        let (w, h) = (cr.right, cr.bottom);

        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
        let old_bmp = SelectObject(mem, bmp as HGDIOBJ);

        let scale = dpi_scale(hwnd);
        let s = |v: i32| -> i32 { ((v as f32) * scale).round() as i32 };

        let bg = CreateSolidBrush(BG);
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        FillRect(mem, &full, bg);
        DeleteObject(bg as HGDIOBJ);

        let state = with_state(|s| s.clone());
        let hover = *HOVER.lock().unwrap();
        let levels = *HOVER_LEVEL.lock().unwrap();

        let pct_font = CreateFontW(-s(30), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let brand_font = CreateFontW(-s(9), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let mv_font = CreateFontW(-s(9), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let status_font = CreateFontW(-s(14), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let text_font = CreateFontW(-s(11), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let small_font = CreateFontW(-s(10), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let btn_font = CreateFontW(-s(12), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());

        let (main_col, status_col, dot_col) = match state.tone {
            Tone::Charging => (GREEN, GREEN, GREEN),
            Tone::Low => (RED, RED, RED),
            Tone::Normal => (rgb(250, 250, 250), rgb(234, 234, 240), rgb(126, 126, 136)),
        };

        // Top: big percentage, brand, voltage.
        let pct = match state.percent {
            Some(p) => format!("{p}%"),
            None => "—".into(),
        };
        text(mem, &pct, s(12), s(6), s(130), s(38), pct_font, main_col, DT_LEFT);
        text(mem, "LOGITECH G435", s(142), s(12), s(114), s(14), brand_font, rgb(132, 132, 142), DT_RIGHT);
        if !state.millivolts.is_empty() {
            text(mem, &state.millivolts, s(152), s(29), s(104), s(12), mv_font, rgb(120, 120, 130), DT_RIGHT);
        }

        let div_brush = CreateSolidBrush(rgb(38, 38, 42));
        let div = RECT { left: s(12), top: s(48), right: w - s(12), bottom: s(49) };
        FillRect(mem, &div, div_brush);
        DeleteObject(div_brush as HGDIOBJ);

        // Status block: coloured dot + state word, then two estimate lines.
        let dot_brush = CreateSolidBrush(dot_col);
        let old_brush = SelectObject(mem, dot_brush as HGDIOBJ);
        let old_pen = SelectObject(mem, GetStockObject(NULL_PEN));
        Ellipse(mem, s(12), s(54), s(20), s(62));
        SelectObject(mem, old_pen);
        SelectObject(mem, old_brush);
        DeleteObject(dot_brush as HGDIOBJ);

        text(mem, &state.line1, s(27), s(48), s(210), s(18), status_font, status_col, DT_LEFT);
        text(mem, &state.line2, s(12), s(68), s(244), s(16), text_font, rgb(212, 212, 220), DT_LEFT);
        if !state.line3.is_empty() {
            text(mem, &state.line3, s(12), s(84), s(244), s(14), small_font, rgb(150, 150, 160), DT_LEFT);
        }

        for (i, b) in buttons().iter().enumerate() {
            let hovered = hover == Some(b.id);
            let active = b.toggle
                && ((b.id == ID_AUTOSTART && state.autostart)
                    || (b.id == ID_NOTIFY && state.notify_low)
                    || (b.id == ID_COMBOS && state.combos_open));
            let lvl = if hovered { levels[i].max(0.55) } else { levels[i] };
            let (fill, border_col, text_col) = if active {
                (rgb(238, 238, 240), rgb(238, 238, 240), rgb(16, 16, 18))
            } else {
                (
                    lerp_color(rgb(26, 26, 31), rgb(48, 48, 56), lvl),
                    lerp_color(rgb(54, 54, 62), rgb(98, 98, 108), lvl),
                    lerp_color(rgb(220, 220, 226), rgb(255, 255, 255), lvl),
                )
            };
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(PS_SOLID, 1, border_col);
            let op = SelectObject(mem, pen as HGDIOBJ);
            let ob = SelectObject(mem, brush as HGDIOBJ);
            RoundRect(mem, s(b.x), s(b.y), s(b.x + b.w), s(b.y + b.h), s(12), s(12));
            SelectObject(mem, ob);
            SelectObject(mem, op);
            DeleteObject(pen as HGDIOBJ);
            DeleteObject(brush as HGDIOBJ);

            let label: String = match b.id {
                ID_REFRESH => tr(state.lang, "Refresh", "Обновить").into(),
                ID_AUTOSTART => {
                    if state.autostart {
                        format!("{} ✓", tr(state.lang, "Autostart", "Автозапуск"))
                    } else {
                        tr(state.lang, "Autostart", "Автозапуск").to_string()
                    }
                }
                ID_COMBOS => format!(
                    "{} {}",
                    tr(state.lang, "Commands", "Команды"),
                    if state.combos_open { "▸" } else { "◂" }
                ),
                ID_LANG => match state.lang {
                    Lang::En => "Language: EN".into(),
                    Lang::Ru => "Язык: RU".into(),
                },
                ID_NOTIFY => {
                    if state.notify_low {
                        tr(state.lang, "Low alert: ON", "Оповещ.: ВКЛ").into()
                    } else {
                        tr(state.lang, "Low alert: OFF", "Оповещ.: ВЫКЛ").into()
                    }
                }
                ID_QUIT => tr(state.lang, "Quit", "Выход").into(),
                ID_DONATE => match state.lang {
                    Lang::En => "\u{2665}  Support".into(),
                    Lang::Ru => "\u{2665}  Поддержать".into(),
                },
                _ => String::new(),
            };
            let mut rc = RECT {
                left: s(b.x + 14),
                top: s(b.y),
                right: s(b.x + b.w - 10),
                bottom: s(b.y + b.h),
            };
            let old = SelectObject(mem, btn_font as HGDIOBJ);
            SetBkMode(mem, TRANSPARENT as i32);
            SetTextColor(mem, text_col);
            let mut wide = to_wide(&label);
            DrawTextW(mem, wide.as_mut_ptr(), -1, &mut rc as *mut RECT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            SelectObject(mem, old);
        }

        DeleteObject(pct_font as HGDIOBJ);
        DeleteObject(brand_font as HGDIOBJ);
        DeleteObject(mv_font as HGDIOBJ);
        DeleteObject(status_font as HGDIOBJ);
        DeleteObject(text_font as HGDIOBJ);
        DeleteObject(small_font as HGDIOBJ);
        DeleteObject(btn_font as HGDIOBJ);

        BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        DeleteObject(bmp as HGDIOBJ);
        DeleteDC(mem);
        EndPaint(hwnd, &mut ps);
    }
}

unsafe fn paint_panel(hwnd: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);

        let mut cr: RECT = zeroed();
        GetClientRect(hwnd, &mut cr);
        let (w, h) = (cr.right, cr.bottom);

        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
        let old_bmp = SelectObject(mem, bmp as HGDIOBJ);

        let scale = dpi_scale(hwnd);
        let s = |v: i32| -> i32 { ((v as f32) * scale).round() as i32 };

        let bg = CreateSolidBrush(BG);
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        FillRect(mem, &full, bg);
        DeleteObject(bg as HGDIOBJ);

        let lang = with_state(|s| s.lang);
        let header_font = CreateFontW(-s(13), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let sub_font = CreateFontW(-s(9), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let item_font = CreateFontW(-s(10), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());

        text(mem, tr(lang, "Commands", "Команды"), s(12), s(10), s(PW - 24), s(20), header_font, rgb(244, 244, 248), DT_LEFT);
        text(
            mem,
            tr(lang, "Handled inside the headset", "Выполняются на гарнитуре"),
            s(12),
            s(30),
            s(PW - 24),
            s(14),
            sub_font,
            rgb(138, 138, 148),
            DT_LEFT,
        );

        let div_brush = CreateSolidBrush(rgb(38, 38, 42));
        let div = RECT { left: s(12), top: s(46), right: w - s(12), bottom: s(47) };
        FillRect(mem, &div, div_brush);
        DeleteObject(div_brush as HGDIOBJ);

        let labels: Vec<String> = combo_labels(lang).collect();
        let dot_brush = CreateSolidBrush(rgb(96, 200, 128));
        for (i, label) in labels.iter().enumerate() {
            let y = s(50 + i as i32 * 18);
            let old_brush = SelectObject(mem, dot_brush as HGDIOBJ);
            let old_pen = SelectObject(mem, GetStockObject(NULL_PEN));
            Ellipse(mem, s(12), y + s(6), s(17), y + s(11));
            SelectObject(mem, old_pen);
            SelectObject(mem, old_brush);
            text(mem, label, s(22), y, s(PW - 34), s(16), item_font, rgb(214, 214, 222), DT_LEFT);
        }
        DeleteObject(dot_brush as HGDIOBJ);

        DeleteObject(header_font as HGDIOBJ);
        DeleteObject(sub_font as HGDIOBJ);
        DeleteObject(item_font as HGDIOBJ);

        BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        DeleteObject(bmp as HGDIOBJ);
        DeleteDC(mem);
        EndPaint(hwnd, &mut ps);
    }
}

unsafe fn paint_toast(hwnd: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);

        let mut cr: RECT = zeroed();
        GetClientRect(hwnd, &mut cr);
        let (w, h) = (cr.right, cr.bottom);

        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
        let old_bmp = SelectObject(mem, bmp as HGDIOBJ);

        let scale = dpi_scale(hwnd);
        let s = |v: i32| -> i32 { ((v as f32) * scale).round() as i32 };

        let bg = CreateSolidBrush(BG);
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        FillRect(mem, &full, bg);
        DeleteObject(bg as HGDIOBJ);

        // Thin red accent on the left edge.
        let accent = CreateSolidBrush(RED);
        let bar = RECT { left: s(1), top: s(10), right: s(4), bottom: h - s(10) };
        FillRect(mem, &bar, accent);
        DeleteObject(accent as HGDIOBJ);

        let (title, body) = TOAST_TEXT.lock().unwrap().clone();
        let title_font = CreateFontW(-s(13), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let body_font = CreateFontW(-s(11), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let close_font = CreateFontW(-s(14), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());

        // Red status dot.
        let dot = CreateSolidBrush(RED);
        let old_brush = SelectObject(mem, dot as HGDIOBJ);
        let old_pen = SelectObject(mem, GetStockObject(NULL_PEN));
        Ellipse(mem, s(13), s(16), s(21), s(24));
        SelectObject(mem, old_pen);
        SelectObject(mem, old_brush);
        DeleteObject(dot as HGDIOBJ);

        text(mem, &title, s(29), s(10), s(210), s(18), title_font, RED, DT_LEFT);
        text(mem, &body, s(29), s(31), s(232), s(16), body_font, rgb(186, 186, 196), DT_LEFT);

        let hovered = TOAST_HOVER.load(Ordering::SeqCst);
        if hovered {
            let hb = CreateSolidBrush(rgb(40, 40, 47));
            let pen = CreatePen(PS_SOLID, 1, rgb(58, 58, 68));
            let op = SelectObject(mem, pen as HGDIOBJ);
            let ob = SelectObject(mem, hb as HGDIOBJ);
            RoundRect(mem, s(TW - 34), s(8), s(TW - 10), s(32), s(8), s(8));
            SelectObject(mem, ob);
            SelectObject(mem, op);
            DeleteObject(pen as HGDIOBJ);
            DeleteObject(hb as HGDIOBJ);
        }
        text(
            mem,
            "×",
            s(TW - 34),
            s(8),
            s(24),
            s(24),
            close_font,
            if hovered { rgb(255, 255, 255) } else { rgb(150, 150, 160) },
            DT_CENTER,
        );

        DeleteObject(title_font as HGDIOBJ);
        DeleteObject(body_font as HGDIOBJ);
        DeleteObject(close_font as HGDIOBJ);

        BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        DeleteObject(bmp as HGDIOBJ);
        DeleteDC(mem);
        EndPaint(hwnd, &mut ps);
    }
}

fn toast_close_hit(hwnd: HWND, lparam: LPARAM) -> bool {
    let scale = dpi_scale(hwnd);
    let x = ((lparam as i16 as i32) as f32 / scale).round() as i32;
    let y = (((lparam >> 16) as i16 as i32) as f32 / scale).round() as i32;
    x >= TW - 40 && x <= TW - 6 && y >= 4 && y <= 36
}

unsafe fn play_notify_sound() {
    unsafe {
        let alias = to_wide("SystemNotification");
        let played = PlaySoundW(alias.as_ptr(), null_mut(), SND_ALIAS | SND_ASYNC);
        if played == 0 {
            let fallback = to_wide("SystemExclamation");
            PlaySoundW(
                fallback.as_ptr(),
                null_mut(),
                SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
}

unsafe fn hide_toast(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
        KillTimer(hwnd, TIMER_TOAST);
        *TOAST_ANIM.lock().unwrap() = None;
        TOAST_HOVER.store(false, Ordering::SeqCst);
    }
}

unsafe fn show_toast() {
    unsafe {
        let hwnd = TOAST.load(Ordering::SeqCst) as HWND;
        if hwnd.is_null() {
            return;
        }

        let (lang, pct, line2) = with_state(|s| (s.lang, s.percent, s.line2.clone()));
        let title = tr(lang, "Low battery", "Низкий заряд").to_string();
        let body = format!("G435 · {}% · {line2}", pct.unwrap_or(0));
        *TOAST_TEXT.lock().unwrap() = (title, body);

        let mut wa: RECT = zeroed();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut wa as *mut RECT as *mut core::ffi::c_void,
            0,
        );
        if ok == 0 {
            wa = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
        }
        let scale = dpi_scale(hwnd);
        let ww = ((TW as f32) * scale).round() as i32;
        let hh = ((TH as f32) * scale).round() as i32;
        let margin = ((16.0 * scale).round() as i32).max(8);
        let x = wa.right - ww - margin;
        let y = wa.bottom - hh - margin;
        let slide = ((16.0 * scale).round() as i32).max(6);

        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y + slide,
            ww,
            hh,
            SWP_NOACTIVATE,
        );
        apply_window_style(hwnd);
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        *TOAST_ANIM.lock().unwrap() = Some(ToastAnim { start: Instant::now(), x, y });
        KillTimer(hwnd, TIMER_TOAST);
        SetTimer(hwnd, TIMER_TOAST, 16, None);
        InvalidateRect(hwnd, null(), 0);
        UpdateWindow(hwnd);
        play_notify_sound();
    }
}

unsafe fn animate_toast(hwnd: HWND) {
    unsafe {
        let (x, y, elapsed) = {
            let guard = TOAST_ANIM.lock().unwrap();
            match guard.as_ref() {
                Some(a) => (a.x, a.y, a.start.elapsed().as_secs_f32()),
                None => return,
            }
        };

        let (alpha, dy) = if elapsed < TOAST_FADE {
            let t = (elapsed / TOAST_FADE).clamp(0.0, 1.0);
            (t, ((1.0 - ease_out(t)) * 16.0).round() as i32)
        } else if elapsed < TOAST_HOLD {
            (1.0, 0)
        } else {
            let t = ((elapsed - TOAST_HOLD) / TOAST_FADE).clamp(0.0, 1.0);
            (1.0 - t, (ease_out(t) * 12.0).round() as i32)
        };

        SetLayeredWindowAttributes(
            hwnd,
            0,
            (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
            LWA_ALPHA,
        );
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y + dy,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );

        // Highlight the close button while the cursor is over it.
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let mut r: RECT = zeroed();
        GetWindowRect(hwnd, &mut r);
        let scale = dpi_scale(hwnd);
        let close_left = r.left + ((TW - 40) as f32 * scale).round() as i32;
        let close_right = r.left + ((TW - 6) as f32 * scale).round() as i32;
        let close_bottom = r.top + (36.0 * scale).round() as i32;
        let inside = p.x >= close_left && p.x <= close_right && p.y <= close_bottom && p.y >= r.top;
        if TOAST_HOVER.swap(inside, Ordering::SeqCst) != inside {
            InvalidateRect(hwnd, null(), 0);
        }

        if elapsed >= TOAST_HOLD + TOAST_FADE {
            hide_toast(hwnd);
        }
    }
}

unsafe extern "system" fn toast_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint_toast(hwnd);
                0
            }
            WM_ERASEBKGND => 1,
            WM_TIMER => {
                if wparam == TIMER_TOAST {
                    animate_toast(hwnd);
                }
                0
            }
            WM_LBUTTONUP => {
                if toast_close_hit(hwnd, lparam) {
                    hide_toast(hwnd);
                }
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_TOAST);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn tip_text(lang: Lang, id: i32) -> &'static str {
    match id {
        ID_REFRESH => tr(lang, "Read the battery again", "Перечитать заряд"),
        ID_AUTOSTART => tr(lang, "Start with Windows", "Запускать с Windows"),
        ID_COMBOS => tr(lang, "Headset button combos", "Комбинации кнопок гарнитуры"),
        ID_LANG => tr(lang, "Switch language", "Сменить язык"),
        ID_NOTIFY => tr(
            lang,
            "Notify when battery is 15% or less",
            "Уведомлять при заряде ≤15%",
        ),
        ID_QUIT => tr(lang, "Quit the app", "Закрыть программу"),
        ID_DONATE => tr(lang, "Support the developer (DonationAlerts)", "Поддержать разработчика (DonationAlerts)"),
        _ => "",
    }
}

fn tip_hwnd() -> HWND {
    TIP.load(Ordering::SeqCst) as HWND
}

unsafe fn hide_tip() {
    unsafe {
        let t = tip_hwnd();
        if !t.is_null() && IsWindowVisible(t) != 0 {
            ShowWindow(t, SW_HIDE);
        }
    }
}

unsafe fn show_tip(main: HWND, id: i32) {
    unsafe {
        let t = tip_hwnd();
        if t.is_null() {
            return;
        }
        let lang = with_state(|s| s.lang);
        *TIP_TEXT.lock().unwrap() = tip_text(lang, id).to_string();

        let mut mr: RECT = zeroed();
        GetWindowRect(main, &mut mr);
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);

        let mut wa: RECT = zeroed();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut wa as *mut RECT as *mut core::ffi::c_void,
            0,
        );
        if ok == 0 {
            wa = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        }

        let scale = dpi_scale(t);
        let ww = ((TIP_W as f32) * scale).round() as i32;
        let hh = ((TIP_H as f32) * scale).round() as i32;
        let gap = ((8.0 * scale).round() as i32).max(4);

        // Prefer the side of the card where there is room.
        let mut x = mr.right + gap;
        if x + ww > wa.right - gap {
            x = mr.left - ww - gap;
        }
        let mut y = p.y - hh / 2;
        x = x.clamp(wa.left + gap, wa.right - ww - gap);
        y = y.clamp(wa.top + gap, wa.bottom - hh - gap);

        SetWindowPos(t, HWND_TOPMOST, x, y, ww, hh, SWP_NOACTIVATE);
        apply_window_style(t);
        ShowWindow(t, SW_SHOWNOACTIVATE);
        InvalidateRect(t, null(), 0);
        UpdateWindow(t);
    }
}

unsafe fn paint_tip(hwnd: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);

        let mut cr: RECT = zeroed();
        GetClientRect(hwnd, &mut cr);
        let (w, h) = (cr.right, cr.bottom);

        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
        let old_bmp = SelectObject(mem, bmp as HGDIOBJ);

        let scale = dpi_scale(hwnd);
        let s = |v: i32| -> i32 { ((v as f32) * scale).round() as i32 };

        let bg = CreateSolidBrush(BG);
        let full = RECT { left: 0, top: 0, right: w, bottom: h };
        FillRect(mem, &full, bg);

        let pen = CreatePen(PS_SOLID, 1, rgb(58, 58, 70));
        let op = SelectObject(mem, pen as HGDIOBJ);
        let ob = SelectObject(mem, bg as HGDIOBJ);
        RoundRect(mem, 0, 0, w, h, s(10), s(10));
        SelectObject(mem, ob);
        SelectObject(mem, op);
        DeleteObject(pen as HGDIOBJ);
        DeleteObject(bg as HGDIOBJ);

        let font = CreateFontW(-s(11), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, CLEARTYPE, 0, to_wide("Segoe UI").as_ptr());
        let text_value = TIP_TEXT.lock().unwrap().clone();
        text(mem, &text_value, s(10), 0, w - s(20), h, font, rgb(226, 226, 234), DT_LEFT);
        DeleteObject(font as HGDIOBJ);

        BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        DeleteObject(bmp as HGDIOBJ);
        DeleteDC(mem);
        EndPaint(hwnd, &mut ps);
    }
}

unsafe extern "system" fn tip_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint_tip(hwnd);
                0
            }
            WM_ERASEBKGND => 1,
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn hit_test(hwnd: HWND, lparam: LPARAM) -> Option<i32> {
    let scale = dpi_scale(hwnd);
    let x = ((lparam as i16 as i32) as f32 / scale).round() as i32;
    let y = (((lparam >> 16) as i16 as i32) as f32 / scale).round() as i32;
    for b in buttons() {
        if point_in(x, y, b) {
            return Some(b.id);
        }
    }
    None
}

unsafe fn apply_window_style(hwnd: HWND) {
    unsafe {
        // Windows 11 DWM renders genuinely smooth, anti-aliased corners.
        let pref: i32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &pref as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let border: u32 = BG;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border as *const u32 as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn panel_hwnd() -> HWND {
    PANEL.load(Ordering::SeqCst) as HWND
}

unsafe fn hide_panel() {
    unsafe {
        let p = panel_hwnd();
        if !p.is_null() {
            ShowWindow(p, SW_HIDE);
            KillTimer(p, TIMER_PANEL);
            *PANEL_ANIM.lock().unwrap() = None;
        }
    }
}

unsafe fn show_panel(main: HWND) {
    unsafe {
        let p = panel_hwnd();
        if p.is_null() {
            return;
        }
        let mut r: RECT = zeroed();
        GetWindowRect(main, &mut r);
        let scale = dpi_scale(main);
        let pw = ((PW as f32) * scale).round() as i32;
        let ph = r.bottom - r.top;
        let gap = ((PANEL_GAP as f32) * scale).round() as i32;
        let slide = ((18.0 * scale).round() as i32).max(8);
        let margin = ((8.0 * scale).round() as i32).max(4);

        let mut x = r.left - pw - gap;
        let mut dir = 1; // start closer to the main card, slide left
        if x < margin {
            x = r.right + gap;
            dir = -1;
        }
        let y = r.top;
        let start_x = x + dir * slide;

        SetWindowPos(p, HWND_TOPMOST, start_x, y, pw, ph, SWP_NOACTIVATE);
        apply_window_style(p);
        ShowWindow(p, SW_SHOWNOACTIVATE);
        *PANEL_ANIM.lock().unwrap() = Some(SlideAnim {
            start: Instant::now(),
            from_x: start_x,
            from_y: y,
            to_x: x,
            to_y: y,
        });
        SetTimer(p, TIMER_PANEL, 16, None);
        InvalidateRect(p, null(), 0);
        UpdateWindow(p);
    }
}

unsafe fn hide_popup(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
        KillTimer(hwnd, TIMER_ANIM);
        *MAIN_ANIM.lock().unwrap() = None;
        *HOVER.lock().unwrap() = None;
        *HOVER_LEVEL.lock().unwrap() = [0.0; BUTTON_COUNT];
        *TIP_PENDING.lock().unwrap() = None;
        hide_tip();
        hide_panel();
        with_state_mut(|s| s.combos_open = false);
        LAST_HIDE_MS.store(state::now_ms(), Ordering::SeqCst);
    }
}

unsafe fn show_popup(hwnd: HWND) {
    unsafe {
        // Always start with a clean main card; the commands flyout is opened
        // explicitly with the Commands button.
        hide_panel();
        with_state_mut(|s| s.combos_open = false);
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let scale = dpi_scale(hwnd);
        let ww = ((W as f32) * scale).round() as i32;
        let hh = ((H as f32) * scale).round() as i32;
        let x = (p.x - ww / 2).max(8);
        let y = (p.y - hh - 16).max(8);
        let start_y = y + ((12.0 * scale).round() as i32).max(4);

        SetWindowPos(hwnd, HWND_TOPMOST, x, start_y, ww, hh, SWP_NOACTIVATE);
        apply_window_style(hwnd);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetForegroundWindow(hwnd);

        *MAIN_ANIM.lock().unwrap() = Some(SlideAnim {
            start: Instant::now(),
            from_x: x,
            from_y: start_y,
            to_x: x,
            to_y: y,
        });
        SetTimer(hwnd, TIMER_ANIM, 16, None);
        DIRTY.store(true, Ordering::SeqCst);
        InvalidateRect(hwnd, null(), 0);
        UpdateWindow(hwnd);
    }
}

unsafe fn animate_main(hwnd: HWND) {
    unsafe {
        {
            let mut guard = MAIN_ANIM.lock().unwrap();
            if let Some(a) = guard.as_ref() {
                let t = (a.start.elapsed().as_secs_f32() / 0.16).min(1.0);
                let e = ease_out(t);
                let x = lerp(a.from_x, a.to_x, e);
                let y = lerp(a.from_y, a.to_y, e);
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if t >= 1.0 {
                    *guard = None;
                }
            }
        }

        // Hover colour transition.
        let mut h = HOVER.lock().unwrap();
        if h.is_some() {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            let mut r: RECT = zeroed();
            GetWindowRect(hwnd, &mut r);
            if p.x < r.left || p.x >= r.right || p.y < r.top || p.y >= r.bottom {
                *h = None;
            }
        }
        let hover = *h;
        drop(h);

        let mut levels = HOVER_LEVEL.lock().unwrap();
        let mut changed = false;
        for (i, id) in BUTTON_IDS.iter().enumerate() {
            let target = if hover == Some(*id) { 1.0 } else { 0.0 };
            let cur = levels[i];
            let mut next = cur + (target - cur) * 0.30;
            if (target - next).abs() < 0.01 {
                next = target;
            }
            if (next - cur).abs() > 0.001 {
                levels[i] = next;
                changed = true;
            }
        }
        drop(levels);
        if changed {
            InvalidateRect(hwnd, null(), 0);
        }

        // Hover tooltip: a short delay, then a small caption next to the card.
        let mut pending = TIP_PENDING.lock().unwrap();
        match hover {
            None => {
                let had = pending.is_some();
                *pending = None;
                drop(pending);
                if had {
                    hide_tip();
                }
            }
            Some(id) => {
                let due = match *pending {
                    Some((pending_id, since)) if pending_id == id => {
                        since.elapsed().as_secs_f32() >= TIP_DELAY
                    }
                    _ => {
                        *pending = Some((id, Instant::now()));
                        drop(pending);
                        hide_tip();
                        return;
                    }
                };
                drop(pending);
                if due && IsWindowVisible(tip_hwnd()) == 0 {
                    show_tip(hwnd, id);
                }
            }
        }
    }
}

unsafe fn animate_panel(hwnd: HWND) {
    unsafe {
        let mut guard = PANEL_ANIM.lock().unwrap();
        if let Some(a) = guard.as_ref() {
            let t = (a.start.elapsed().as_secs_f32() / 0.18).min(1.0);
            let e = ease_out(t);
            let x = lerp(a.from_x, a.to_x, e);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                a.to_y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            if t >= 1.0 {
                *guard = None;
                KillTimer(hwnd, TIMER_PANEL);
            }
        }
    }
}

unsafe extern "system" fn panel_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint_panel(hwnd);
                0
            }
            WM_ERASEBKGND => 1,
            WM_TIMER => {
                if wparam == TIMER_PANEL {
                    animate_panel(hwnd);
                }
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_PANEL);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                SetTimer(hwnd, TIMER_STATUS, 200, None);
                0
            }
            WM_TIMER => {
                if wparam == TIMER_ANIM {
                    animate_main(hwnd);
                    return 0;
                }
                loop {
                    let m = {
                        let rx = STATUS_RX.lock().unwrap();
                        rx.as_ref().and_then(|r| r.try_recv().ok())
                    };
                    match m {
                        Some(status) => apply_status(status),
                        None => break,
                    }
                }
                if SHOW_REQUESTED.swap(false, Ordering::SeqCst) {
                    let visible = IsWindowVisible(hwnd) != 0;
                    let recently_hidden = state::now_ms()
                        .saturating_sub(LAST_HIDE_MS.load(Ordering::SeqCst))
                        < 400;
                    if visible {
                        hide_popup(hwnd);
                    } else if !recently_hidden {
                        show_popup(hwnd);
                    }
                }
                if DIRTY.swap(false, Ordering::SeqCst) {
                    InvalidateRect(hwnd, null(), 0);
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint(hwnd);
                0
            }
            WM_MOUSEMOVE => {
                let hit = hit_test(hwnd, lparam);
                let mut h = HOVER.lock().unwrap();
                if *h != hit {
                    *h = hit;
                }
                0
            }
            WM_LBUTTONUP => {
                if let Some(id) = hit_test(hwnd, lparam) {
                    *TIP_PENDING.lock().unwrap() = None;
                    hide_tip();
                    match id {
                        ID_REFRESH => {
                            REFRESH_REQUESTED.store(true, Ordering::SeqCst);
                        }
                        ID_AUTOSTART => {
                            with_state_mut(|s| {
                                let want = !s.autostart;
                                let _ = autostart::set_enabled(want);
                                s.autostart = autostart::is_enabled();
                            });
                        }
                        ID_COMBOS => {
                            let open = with_state_mut(|s| {
                                s.combos_open = !s.combos_open;
                                s.combos_open
                            });
                            if open {
                                show_panel(hwnd);
                            } else {
                                hide_panel();
                            }
                        }
                        ID_LANG => {
                            with_state_mut(|s| {
                                s.lang = s.lang.toggle();
                                state::save_lang(s.lang);
                            });
                            let last = LAST_STATUS.lock().unwrap().clone();
                            if let Some(status) = last {
                                apply_status(status);
                            } else {
                                let lang = with_state(|s| s.lang);
                                let pending = Status::Pending.ui(lang);
                                with_state_mut(|s| {
                                    s.line1 = pending.line1;
                                    s.line2 = pending.line2;
                                    s.line3 = pending.line3;
                                    s.millivolts = pending.millivolts;
                                    s.tooltip = pending.tooltip;
                                    s.tone = pending.tone;
                                });
                            }
                            let p = panel_hwnd();
                            if !p.is_null() && IsWindowVisible(p) != 0 {
                                InvalidateRect(p, null(), 0);
                                UpdateWindow(p);
                            }
                        }
                        ID_NOTIFY => {
                            let enabled = with_state_mut(|s| {
                                s.notify_low = !s.notify_low;
                                state::save_notify(s.notify_low);
                                s.notify_low
                            });
                            // Turning it back on while already in the red
                            // zone gives immediate confirmation.
                            let low = with_state(|s| s.tone == Tone::Low);
                            if enabled && low {
                                show_toast();
                            }
                        }
                        ID_QUIT => {
                            DestroyWindow(hwnd);
                            return 0;
                        }
                        ID_DONATE => {
                            unsafe {
                                let url = to_wide("https://www.donationalerts.com/r/wzxvyye");
                                ShellExecuteW(null_mut(), to_wide("open").as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL);
                            }
                        }
                        _ => {}
                    }
                    DIRTY.store(true, Ordering::SeqCst);
                    InvalidateRect(hwnd, null(), 0);
                }
                0
            }
            WM_ACTIVATE => {
                let active = (wparam & 0xffff) as u32;
                if active == 0 && IsWindowVisible(hwnd) != 0 {
                    hide_popup(hwnd);
                }
                0
            }
            WM_CLOSE => {
                hide_popup(hwnd);
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_STATUS);
                KillTimer(hwnd, TIMER_ANIM);
                let p = panel_hwnd();
                if !p.is_null() {
                    DestroyWindow(p);
                }
                let toast = TOAST.load(Ordering::SeqCst) as HWND;
                if !toast.is_null() {
                    DestroyWindow(toast);
                }
                let tip = TIP.load(Ordering::SeqCst) as HWND;
                if !tip.is_null() {
                    DestroyWindow(tip);
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn register(name: &str, proc_: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) -> HWND {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class_name = to_wide(name);
        let bg_brush = CreateSolidBrush(BG);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(proc_),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: bg_brush as HBRUSH,
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
        let _ = class_name;
        hinst as HWND
    }
}

unsafe fn create_main_window() -> HWND {
    unsafe {
        let hinst = register("G435TrayPopup", wnd_proc);
        let class_name = to_wide("G435TrayPopup");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class_name.as_ptr(),
            to_wide("G435").as_ptr(),
            WS_POPUP,
            100,
            100,
            W,
            H,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        apply_window_style(hwnd);
        hwnd
    }
}

unsafe fn create_panel_window() -> HWND {
    unsafe {
        let hinst = register("G435TrayCommands", panel_proc);
        let class_name = to_wide("G435TrayCommands");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            to_wide("G435 Commands").as_ptr(),
            WS_POPUP,
            0,
            0,
            PW,
            H,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        apply_window_style(hwnd);
        hwnd
    }
}

unsafe fn create_tip_window() -> HWND {
    unsafe {
        let hinst = register("G435TrayTip", tip_proc);
        let class_name = to_wide("G435TrayTip");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            to_wide("G435 Tip").as_ptr(),
            WS_POPUP,
            0,
            0,
            TIP_W,
            TIP_H,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        apply_window_style(hwnd);
        hwnd
    }
}

unsafe fn create_toast_window() -> HWND {
    unsafe {
        let hinst = register("G435TrayToast", toast_proc);
        let class_name = to_wide("G435TrayToast");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            class_name.as_ptr(),
            to_wide("G435 Notification").as_ptr(),
            WS_POPUP,
            0,
            0,
            TW,
            TH,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        apply_window_style(hwnd);
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
        hwnd
    }
}

pub fn run(interval: Duration) {
    // Crisp text on scaled displays (safe if already set by the system).
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }

    let lang = state::load_lang();
    let pending = Status::Pending.ui(lang);
    let tooltip = pending.tooltip.clone();
    *STATE.lock().unwrap() = Some(UiState {
        percent: None,
        line1: pending.line1,
        line2: pending.line2,
        line3: pending.line3,
        millivolts: pending.millivolts,
        tooltip: pending.tooltip,
        tooltip_sub: String::new(),
        tone: pending.tone,
        autostart: autostart::is_enabled(),
        notify_low: state::load_notify(),
        combos_open: false,
        lang,
    });

    let (refresh_tx, refresh_rx) = mpsc::channel();
    let (status_tx, status_rx) = mpsc::channel::<Status>();
    *STATUS_RX.lock().unwrap() = Some(status_rx);

    thread::spawn(move || poll_loop(refresh_rx, interval, |s| {
        let _ = status_tx.send(s);
    }));

    // Refresh bridge thread.
    let refresh_tx2 = refresh_tx.clone();
    thread::spawn(move || {
        loop {
            if REFRESH_REQUESTED.swap(false, Ordering::SeqCst) {
                let _ = refresh_tx2.send(());
            }
            std::thread::sleep(Duration::from_millis(120));
        }
    });

    let tray = match TrayIconBuilder::new()
        .with_tooltip(tooltip)
        .with_icon(make_icon(None, Tone::Normal))
        .build()
    {
        Ok(t) => t,
        Err(e) => crate::fail(&format!("failed to create tray icon: {e}")),
    };
    unsafe {
        TRAY = Some(tray);
    }

    // Tray event thread: right-click opens the custom popup.
    thread::spawn(move || {
        loop {
            if let Ok(event) = TrayIconEvent::receiver().recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Right,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    SHOW_REQUESTED.store(true, Ordering::SeqCst);
                }
            }
        }
    });

    unsafe {
        let _hwnd = create_main_window();
        let panel = create_panel_window();
        PANEL.store(panel as isize, Ordering::SeqCst);
        let toast = create_toast_window();
        TOAST.store(toast as isize, Ordering::SeqCst);
        let tip = create_tip_window();
        TIP.store(tip as isize, Ordering::SeqCst);
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
