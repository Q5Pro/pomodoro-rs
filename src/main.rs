//! pomodoro-rs: Terminalde çalışan basit bir Pomodoro odaklanma
//! zamanlayıcısı. Odaklanma/kısa mola/uzun mola döngüsünü otomatik
//! yönetir, terminal ekranında canlı geri sayım gösterir.
//!
//! Kullanım:
//!     pomodoro-rs                              # Varsayılan: 25dk odaklanma, 5dk mola
//!     pomodoro-rs --focus 50 --short-break 10    # Özel süreler (dakika)
//!     pomodoro-rs --sessions 4                    # Toplam 4 odaklanma oturumu sonra dur
//!     pomodoro-rs --no-sound                       # Terminal zil sesini kapat

use std::env;
use std::io::{self, Write};
use std::process;
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    fn label(&self) -> &'static str {
        match self {
            Phase::Focus => "🍅 ODAKLANMA",
            Phase::ShortBreak => "☕ KISA MOLA",
            Phase::LongBreak => "🌴 UZUN MOLA",
        }
    }
}

struct Config {
    focus_minutes: u64,
    short_break_minutes: u64,
    long_break_minutes: u64,
    sessions_before_long_break: u64,
    max_sessions: Option<u64>,
    sound_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            sessions_before_long_break: 4,
            max_sessions: None,
            sound_enabled: true,
        }
    }
}

fn parse_args(args: &[String]) -> Config {
    let mut config = Config::default();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--focus" => {
                if let Some(v) = args.get(i + 1) {
                    config.focus_minutes = v.parse().unwrap_or(25);
                    i += 1;
                }
            }
            "--short-break" => {
                if let Some(v) = args.get(i + 1) {
                    config.short_break_minutes = v.parse().unwrap_or(5);
                    i += 1;
                }
            }
            "--long-break" => {
                if let Some(v) = args.get(i + 1) {
                    config.long_break_minutes = v.parse().unwrap_or(15);
                    i += 1;
                }
            }
            "--sessions" => {
                if let Some(v) = args.get(i + 1) {
                    config.max_sessions = v.parse().ok();
                    i += 1;
                }
            }
            "--no-sound" => config.sound_enabled = false,
            "--help" | "-h" => {
                print_help();
                process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }

    config
}

fn print_help() {
    println!("pomodoro-rs — terminal Pomodoro zamanlayıcı\n");
    println!("Kullanım:");
    println!("  pomodoro-rs [seçenekler]\n");
    println!("Seçenekler:");
    println!("  --focus <dk>          Odaklanma süresi (varsayılan: 25)");
    println!("  --short-break <dk>    Kısa mola süresi (varsayılan: 5)");
    println!("  --long-break <dk>     Uzun mola süresi (varsayılan: 15)");
    println!("  --sessions <N>        Bu kadar odaklanma oturumundan sonra dur (varsayılan: sınırsız)");
    println!("  --no-sound            Terminal zil sesini kapat");
    println!("  --help, -h            Bu yardım mesajını göster");
}

fn format_time(remaining_secs: u64) -> String {
    let minutes = remaining_secs / 60;
    let seconds = remaining_secs % 60;
    format!("{:02}:{:02}", minutes, seconds)
}

fn draw_progress_bar(elapsed: u64, total: u64, width: usize) -> String {
    let progress = if total > 0 { elapsed as f64 / total as f64 } else { 0.0 };
    let filled = (progress * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(width - filled))
}

fn run_timer(phase: Phase, minutes: u64, sound_enabled: bool) {
    let total_seconds = minutes * 60;

    println!("\n{}", phase.label());
    println!("Süre: {} dakika — Durdurmak için Ctrl+C\n", minutes);

    for elapsed in 0..=total_seconds {
        let remaining = total_seconds - elapsed;
        let bar = draw_progress_bar(elapsed, total_seconds, 30);

        print!("\r{}  {}  kaldı: {}   ", bar, format_time(remaining), format_time(remaining));
        io::stdout().flush().unwrap();

        if remaining == 0 {
            break;
        }
        thread::sleep(Duration::from_secs(1));
    }

    println!();

    if sound_enabled {
        // Terminal zil karakteri (\x07) — çoğu terminal bunu duyulabilir
        // bir bip veya görsel uyarı olarak gösterir.
        print!("\x07");
        io::stdout().flush().unwrap();
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let config = parse_args(&args);

    println!("🍅 Pomodoro Zamanlayıcı");
    println!("Odaklanma: {}dk | Kısa mola: {}dk | Uzun mola: {}dk ({} oturumda bir)",
        config.focus_minutes, config.short_break_minutes, config.long_break_minutes, config.sessions_before_long_break);

    let mut completed_sessions: u64 = 0;

    loop {
        run_timer(Phase::Focus, config.focus_minutes, config.sound_enabled);
        completed_sessions += 1;
        println!("✓ Tamamlanan odaklanma oturumu: {}", completed_sessions);

        if let Some(max) = config.max_sessions {
            if completed_sessions >= max {
                println!("\n🎉 Hedeflenen {} oturum tamamlandı! Tebrikler.", max);
                break;
            }
        }

        let is_long_break = completed_sessions % config.sessions_before_long_break == 0;
        if is_long_break {
            run_timer(Phase::LongBreak, config.long_break_minutes, config.sound_enabled);
        } else {
            run_timer(Phase::ShortBreak, config.short_break_minutes, config.sound_enabled);
        }
    }
}
