#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod device;
mod icon;
mod protocol;
mod state;
#[cfg(target_os = "linux")]
mod tray_linux;
#[cfg(windows)]
mod tray_windows;

use device::{Reader, Reading};
use state::Lang;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// While something is wrong (dongle unplugged, headset off) retry sooner.
const ERROR_RETRY: Duration = Duration::from_secs(60);
/// While audio is playing, check again for silence this often...
const BUSY_RECHECK: Duration = Duration::from_secs(30);
/// ...but read anyway once a scheduled read is this late.
const MAX_DEFER: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug)]
pub struct BatteryState {
    pub reading: Reading,
    pub charging: bool,
    /// Estimated minutes to 100% when charging.
    pub eta_full: Option<u32>,
    /// Estimated remaining minutes on battery.
    pub eta_left: Option<u32>,
}

#[derive(Clone, Debug)]
pub enum Status {
    Pending,
    Ok(BatteryState),
    Err(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Charging,
    Low,
}

pub struct UiText {
    pub tooltip: String,
    /// Main state word: "On battery" / "Charging" / "Battery low".
    pub line1: String,
    /// Primary estimate: time left, or time to 100%.
    pub line2: String,
    /// Secondary estimate (runtime while charging), may be empty.
    pub line3: String,
    pub millivolts: String,
    pub tone: Tone,
}

impl Status {
    pub fn percent(&self) -> Option<u8> {
        match self {
            Status::Ok(s) => Some(s.reading.percent),
            _ => None,
        }
    }

    pub fn ui(&self, lang: Lang) -> UiText {
        match lang {
            Lang::Ru => self.ui_ru(),
            Lang::En => self.ui_en(),
        }
    }

    fn ui_ru(&self) -> UiText {
        match self {
            Status::Pending => UiText {
                tooltip: "G435: чтение...".into(),
                line1: "Чтение...".into(),
                line2: "Ожидание гарнитуры".into(),
                line3: String::new(),
                millivolts: String::new(),
                tone: Tone::Normal,
            },
            Status::Ok(s) => {
                let pct = s.reading.percent;
                let mv = s.reading.millivolts;
                if s.charging {
                    let to_full = s.eta_full.unwrap_or_else(|| eta_to_full(pct));
                    let left = s.eta_left.unwrap_or_else(|| estimate_left(pct));
                    UiText {
                        tooltip: format!(
                            "G435: {pct}% — на зарядке, до 100% {}, автономность {}",
                            fmt_duration(to_full, Lang::Ru),
                            fmt_duration(left, Lang::Ru)
                        ),
                        line1: "На зарядке".into(),
                        line2: format!("до 100% {}", fmt_duration(to_full, Lang::Ru)),
                        line3: format!("автономность {}", fmt_duration(left, Lang::Ru)),
                        millivolts: format!("{mv} мВ"),
                        tone: Tone::Charging,
                    }
                } else {
                    let low = pct <= 15;
                    let left = s.eta_left.unwrap_or_else(|| estimate_left(pct));
                    UiText {
                        tooltip: format!(
                            "G435: {pct}% — хватит на {}",
                            fmt_duration(left, Lang::Ru)
                        ),
                        line1: if low { "Низкий заряд".into() } else { "От батареи".into() },
                        line2: format!("хватит на {}", fmt_duration(left, Lang::Ru)),
                        line3: String::new(),
                        millivolts: format!("{mv} мВ"),
                        tone: if low { Tone::Low } else { Tone::Normal },
                    }
                }
            }
            Status::Err(e) => UiText {
                tooltip: format!("G435: {e}"),
                line1: "Нет данных".into(),
                line2: e.clone(),
                line3: String::new(),
                millivolts: String::new(),
                tone: Tone::Normal,
            },
        }
    }

    fn ui_en(&self) -> UiText {
        match self {
            Status::Pending => UiText {
                tooltip: "G435: reading...".into(),
                line1: "Reading...".into(),
                line2: "Waiting for headset".into(),
                line3: String::new(),
                millivolts: String::new(),
                tone: Tone::Normal,
            },
            Status::Ok(s) => {
                let pct = s.reading.percent;
                let mv = s.reading.millivolts;
                if s.charging {
                    let to_full = s.eta_full.unwrap_or_else(|| eta_to_full(pct));
                    let left = s.eta_left.unwrap_or_else(|| estimate_left(pct));
                    UiText {
                        tooltip: format!(
                            "G435: {pct}% — charging, to 100% {}, runtime {}",
                            fmt_duration(to_full, Lang::En),
                            fmt_duration(left, Lang::En)
                        ),
                        line1: "Charging".into(),
                        line2: format!("to 100% {}", fmt_duration(to_full, Lang::En)),
                        line3: format!("runtime {}", fmt_duration(left, Lang::En)),
                        millivolts: format!("{mv} mV"),
                        tone: Tone::Charging,
                    }
                } else {
                    let low = pct <= 15;
                    let left = s.eta_left.unwrap_or_else(|| estimate_left(pct));
                    UiText {
                        tooltip: format!(
                            "G435: {pct}% — {} left",
                            fmt_duration(left, Lang::En)
                        ),
                        line1: if low { "Battery low".into() } else { "On battery".into() },
                        line2: format!("{} left", fmt_duration(left, Lang::En)),
                        line3: String::new(),
                        millivolts: format!("{mv} mV"),
                        tone: if low { Tone::Low } else { Tone::Normal },
                    }
                }
            }
            Status::Err(e) => UiText {
                tooltip: format!("G435: {e}"),
                line1: "No data".into(),
                line2: e.clone(),
                line3: String::new(),
                millivolts: String::new(),
                tone: Tone::Normal,
            },
        }
    }
}

fn fmt_duration(total_min: u32, lang: Lang) -> String {
    let h = total_min / 60;
    let m = total_min % 60;
    match lang {
        Lang::Ru => if h > 0 { format!("~{h} ч {m:02} мин") } else { format!("~{m} мин") },
        Lang::En => if h > 0 { format!("~{h} h {m:02} min") } else { format!("~{m} min") },
    }
}

fn estimate_left(percent: u8) -> u32 {
    // Logitech G435 spec: ~18 hours on a full charge (estimate, depends on volume/mic).
    (percent as f32 / 100.0 * 18.0 * 60.0).round() as u32
}

#[derive(Clone)]
struct Sample {
    at: Instant,
    percent: u8,
    mv: u16,
}

/// Median of the most recent millivolts: removes voltage noise before the
/// percent curve turns it into visible 1% jumps.
fn median_mv(history: &[Sample]) -> u16 {
    let n = history.len().min(3);
    if n == 0 {
        return 0;
    }
    let mut v: Vec<u16> = history[history.len() - n..].iter().map(|s| s.mv).collect();
    v.sort_unstable();
    v[n / 2]
}

/// A stable percentage from the smoothed voltage: the raw curve value, but
/// with a deadband so the display does not flutter between 92/93.
fn stable_percent(
    candidate: u8,
    shown: Option<u8>,
    streak: u32,
    charging: bool,
) -> u8 {
    let Some(prev) = shown else { return candidate };
    if candidate == prev {
        return prev;
    }
    if candidate > prev {
        // While charging a rise is real progress; on battery wait for a
        // second read so a noisy spike does not move the number.
        if charging || streak >= 2 { candidate } else { prev }
    } else if streak >= 2 {
        candidate
    } else {
        prev
    }
}

/// Rough time to 100% while charging. The CV phase near full is slow, so the
/// last 20% is priced at ~4 min/% instead of 1.5 min/%.
fn eta_to_full(percent: u8) -> u32 {
    let left = 100u32.saturating_sub(percent as u32);
    let minutes = if percent >= 80 { left * 4 } else { left * 3 / 2 };
    minutes.max(1)
}

/// Best-effort charging detection. The dongle does not expose a charge flag,
/// so we look for a sustained voltage rise over the recent history. Near full
/// the Li-Po sits in the CV phase and climbs only a few mV per hour, so the
/// thresholds get more lenient as the observation window grows.
fn infer_charging(history: &[Sample]) -> bool {
    // Two reads are enough: the seed sample from the previous run plus one
    // fresh read. This matters when the user plugs the cable and immediately
    // presses Refresh (a third sample would take 30+ minutes).
    if history.len() < 2 {
        return false;
    }
    let last = &history[history.len() - 1];
    if last.percent >= 100 {
        return false;
    }

    let window = Duration::from_secs(3 * 60 * 60);
    let mut in_window: Vec<&Sample> = history
        .iter()
        .rev()
        .take_while(|s| last.at.saturating_duration_since(s.at) <= window)
        .collect();
    if in_window.len() < 2 {
        return false;
    }
    in_window.reverse(); // oldest -> newest

    let baseline = |samples: &[&Sample]| -> u16 {
        if samples.len() >= 3 {
            let mut v: Vec<u16> = samples[..3].iter().map(|s| s.mv).collect();
            v.sort_unstable();
            v[1]
        } else {
            // With only two reads the "median of three" would pick the newer
            // one on both ends and hide the whole rise.
            samples[0].mv
        }
    };
    let base = baseline(&in_window);
    // Current level: median of the newest three reads (reacts faster than the
    // 7-sample display smoother).
    let cur = if history.len() >= 3 {
        let n = history.len().min(3);
        let mut v: Vec<u16> = history[history.len() - n..].iter().map(|s| s.mv).collect();
        v.sort_unstable();
        v[n / 2]
    } else {
        last.mv
    };
    let dt_min = last
        .at
        .saturating_duration_since(in_window[0].at)
        .as_secs_f32()
        / 60.0;
    let rise = cur as i32 - base as i32;

    // A plugged-in charger lifts the terminal voltage almost immediately, so
    // a clear jump over a short window is the fastest reliable signal.
    (rise >= 9 && dt_min >= 3.0)
        || (rise >= 6 && dt_min >= 20.0)
        || (rise >= 20 && dt_min >= 8.0)
        || (rise >= 12 && dt_min >= 30.0)
        || (rise >= 8 && dt_min >= 50.0)
        || (rise >= 5 && dt_min >= 90.0)
        || (rise >= 4 && dt_min >= 45.0 && last.percent >= 80)
}

/// Reads the battery every `interval` (or when something arrives on
/// `refresh`) and reports each result. Scheduled reads wait until the headset
/// is silent, up to `MAX_DEFER`; manual ones happen right away.
/// Returns when `refresh` is closed.
pub fn poll_loop(refresh: Receiver<()>, interval: Duration, on_update: impl Fn(Status)) {
    let mut reader = Reader::new();
    let mut due = Instant::now();
    let mut history: Vec<Sample> = Vec::new();
    let mut charge_hold: Option<Instant> = None;
    let mut display_pct: Option<u8> = None;
    let mut stable_candidate: Option<u8> = None;
    let mut candidate_streak: u32 = 0;

    // Seed from last saved reading so we can detect "charging" across restarts.
    if let Some(prev) = state::load() {
        let age_ms = state::now_ms().saturating_sub(prev.ts_ms);
        if age_ms < 12 * 60 * 60 * 1000 {
            let age = Duration::from_millis(age_ms);
            history.push(Sample { at: Instant::now() - age, percent: prev.percent, mv: prev.mv });
        }
    }

    let mut manual = true;
    loop {
        let wait = if !manual && due.elapsed() < MAX_DEFER && audio::headset_busy() {
            device::debug(|| "audio active, deferring read".into());
            BUSY_RECHECK
        } else {
            let status = match reader.read_battery() {
                Ok(r) => {
                    let now = Instant::now();
                    let sample = Sample { at: now, percent: r.percent, mv: r.millivolts };
                    // Rapid manual refreshes must not flood the history and
                    // hide a slow charging trend: keep one sample per ~3 min.
                    // Always keep the seed as a baseline though, otherwise
                    // plugging in and refreshing immediately leaves a single
                    // sample and charging can never be inferred.
                    let have_baseline = history.len() >= 2;
                    let replaced = match history.last_mut() {
                        Some(last)
                            if have_baseline
                                && now.saturating_duration_since(last.at)
                                    < Duration::from_secs(180) =>
                        {
                            *last = sample.clone();
                            true
                        }
                        _ => false,
                    };
                    if !replaced {
                        history.push(sample);
                        if history.len() > 24 {
                            history.remove(0);
                        }
                    }
                    let auto_charging = infer_charging(&history);
                    if auto_charging {
                        // Keep the state for a while: the next read may land
                        // in a flat part of the curve.
                        charge_hold = Some(now + Duration::from_secs(30 * 60));
                    }
                    let charging = auto_charging || charge_hold.is_some_and(|t| now < t);

                    let mv = median_mv(&history);
                    let candidate = protocol::millivolts_to_percent(mv);
                    if stable_candidate == Some(candidate) {
                        candidate_streak = candidate_streak.saturating_add(1);
                    } else {
                        stable_candidate = Some(candidate);
                        candidate_streak = 1;
                    }
                    let pct = stable_percent(candidate, display_pct, candidate_streak, charging);
                    display_pct = Some(pct);

                    let eta_full = if charging { Some(eta_to_full(pct)) } else { None };
                    let eta_left = Some(estimate_left(pct));
                    state::save(pct, mv);
                    Status::Ok(BatteryState {
                        reading: Reading { percent: pct, millivolts: mv },
                        charging,
                        eta_full,
                        eta_left,
                    })
                }
                Err(e) => Status::Err(e.to_string()),
            };
            let wait = if matches!(status, Status::Ok(_)) { interval } else { ERROR_RETRY.min(interval) };
            on_update(status);
            due = Instant::now() + wait;
            wait
        };
        manual = match refresh.recv_timeout(wait) {
            Ok(()) => {
                while refresh.try_recv().is_ok() {}
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
    }
}
/// Headset-side functions from the G435 quick start guide. They are handled
/// inside the headset and send nothing over USB, so the tray can only list them.
pub const BUTTON_COMBOS: &[(&str, &str)] = &[
    ("Mic mute · Mute (1×)", "Микрофон · Mute (1×)"),
    ("Sidetone · Mute (2×)", "Сайдтон · Mute (2×)"),
    ("Sidetone level · Mute + Vol", "Сайдтон · Mute + Vol"),
    ("100 dB · Mute + Vol+ (3s)", "100 дБ · Mute + Vol+ (3с)"),
    ("85 dB · Mute + Vol− (3s)", "85 дБ · Mute + Vol− (3с)"),
    ("Battery · Power (1×)", "Заряд · Power (1×)"),
    ("LIGHTSPEED/BT · hold Mute", "LIGHTSPEED/BT · держать Mute"),
    ("Pairing · Power + Mute (3s)", "Сопряжение · Power + Mute (3с)"),
    ("On/off · Power 1.5s / 3s", "Вкл/выкл · Power 1,5с / 3с"),
];

pub fn combo_labels(lang: Lang) -> impl Iterator<Item = String> {
    BUTTON_COMBOS.iter().map(move |(en, ru)| match lang {
        Lang::En => (*en).to_string(),
        Lang::Ru => (*ru).to_string(),
    })
}

const USAGE: &str = "\
g435-tray: tray icon with Logitech G435 (LIGHTSPEED) battery level

Usage: g435-tray [options]
  --once            read battery once, print and exit
  --interval <min>  minutes between reads (default 15)
  -h, --help        show this help

Automatic reads wait while the headset is playing audio (up to 30 min),
because each read briefly interrupts audio and mic (~0.6 s).

G435_DEBUG=1 prints HID traffic to stderr.";

fn main() {
    let mut once = false;
    let mut interval = Duration::from_secs(15 * 60);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--once" => once = true,
            "--interval" => match args.next().and_then(|v| v.parse::<u64>().ok()) {
                Some(min) if min > 0 => interval = Duration::from_secs(min * 60),
                _ => fail("--interval requires a number of minutes > 0"),
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                return;
            }
            other => fail(&format!("unknown argument: {other}")),
        }
    }

    if once {
        let lang = state::load_lang();
        match Reader::new().read_battery() {
            Ok(r) => {
                let ui = (Status::Ok(BatteryState {
                    reading: r,
                    charging: false,
                    eta_full: None,
                    eta_left: Some(estimate_left(r.percent)),
                })).ui(lang);
                println!("{}", ui.line1);
                println!("{}", ui.line2);
                if !ui.line3.is_empty() {
                    println!("{}", ui.line3);
                }
                if !ui.millivolts.is_empty() {
                    println!("{}", ui.millivolts);
                }
            }
            Err(e) => fail(&e.to_string()),
        }
        return;
    }

    #[cfg(target_os = "linux")]
    tray_linux::run(interval);
    #[cfg(windows)]
    tray_windows::run(interval);
}

fn fail(msg: &str) -> ! {
    eprintln!("g435-tray: {msg}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(now: Instant, mins_ago: u64, percent: u8, mv: u16) -> Sample {
        Sample {
            at: now - Duration::from_secs(mins_ago * 60),
            percent,
            mv,
        }
    }

    #[test]
    fn detects_slow_charge() {
        let now = Instant::now();
        let history = vec![
            s(now, 120, 90, 4100),
            s(now, 90, 91, 4110),
            s(now, 60, 92, 4120),
            s(now, 30, 92, 4125),
            s(now, 0, 93, 4135),
        ];
        assert!(infer_charging(&history));
    }

    #[test]
    fn detects_charge_from_two_reads() {
        let now = Instant::now();
        let pair = vec![s(now, 120, 92, 4120), s(now, 0, 92, 4132)];
        assert!(infer_charging(&pair));

        let flat = vec![s(now, 120, 92, 4122), s(now, 0, 92, 4123)];
        assert!(!infer_charging(&flat));
    }

    #[test]
    fn ignores_flat_and_falling() {
        let now = Instant::now();
        let flat = vec![
            s(now, 120, 92, 4122),
            s(now, 60, 92, 4122),
            s(now, 0, 92, 4122),
        ];
        assert!(!infer_charging(&flat));

        let falling = vec![
            s(now, 120, 93, 4135),
            s(now, 60, 92, 4122),
            s(now, 0, 91, 4110),
        ];
        assert!(!infer_charging(&falling));
    }

    #[test]
    fn percent_hysteresis() {
        assert_eq!(stable_percent(93, Some(92), 1, false), 92);
        assert_eq!(stable_percent(93, Some(92), 2, false), 93);
        assert_eq!(stable_percent(93, Some(92), 1, true), 93);
        assert_eq!(stable_percent(91, Some(92), 1, false), 92);
        assert_eq!(stable_percent(91, Some(92), 2, false), 91);
    }

    fn state(pct: u8, charging: bool) -> BatteryState {
        BatteryState {
            reading: Reading { percent: pct, millivolts: 4100 },
            charging,
            eta_full: if charging { Some(30) } else { None },
            eta_left: Some(estimate_left(pct)),
        }
    }

    #[test]
    fn charging_has_two_separate_estimates() {
        let ui = Status::Ok(state(92, true)).ui(Lang::En);
        assert_eq!(ui.tone, Tone::Charging);
        assert!(ui.line1.contains("Charging"));
        assert!(ui.line2.contains("to 100%"));
        assert!(ui.line3.contains("runtime"));
        assert!(!ui.line2.contains("runtime"));
    }

    #[test]
    fn low_battery_is_red_and_normal_is_neutral() {
        assert_eq!(Status::Ok(state(10, false)).ui(Lang::En).tone, Tone::Low);
        let normal = Status::Ok(state(60, false)).ui(Lang::En);
        assert_eq!(normal.tone, Tone::Normal);
        assert!(normal.line2.contains("left"));
        assert!(normal.line3.is_empty());
    }
}


