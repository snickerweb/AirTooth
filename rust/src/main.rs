// AirTooth: iPhone-Ton am PC, nur ein Symbol in der Infoleiste, Bluetooth oder AirPlay.
// Ohne Argument läuft der Wächter, der das Symbol (--tray) startet und nach Fehlern neu startet.
#![windows_subsystem = "windows"]

mod airplay;
mod bluetooth;
mod tray;

use std::{fs::OpenOptions, io::Write, path::PathBuf, process::Command, thread, time::{Duration, Instant}};
use windows::{core::w, Win32::{Foundation::{GetLastError, ERROR_ALREADY_EXISTS}, System::{SystemInformation::GetLocalTime, Threading::CreateMutexW}}};

pub const EXIT_QUIT: i32 = 0;
pub const EXIT_RESTART: i32 = 3;

pub fn app_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default()
}

pub fn log(text: &str) {
    let t = unsafe { GetLocalTime() };
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(app_dir().join("app.log")) {
        let _ = writeln!(f, "{:02}.{:02}. {:02}:{:02}:{:02} {text}", t.wDay, t.wMonth, t.wHour, t.wMinute, t.wSecond);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--tray") {
        let code = tray::run().unwrap_or_else(|e| { log(&format!("Fehler im Symbol: {e}")); 1 });
        std::process::exit(code);
    }
    supervise();
}

fn supervise() {
    let _mutex = unsafe { CreateMutexW(None, true, w!("Local\\AirToothWaechter")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS { return; }
    let Ok(exe) = std::env::current_exe() else { return };
    let mut delay = 2;
    loop {
        let started = Instant::now();
        match Command::new(&exe).arg("--tray").status() {
            Ok(s) if s.code() == Some(EXIT_QUIT) => break,
            Ok(s) if s.code() == Some(EXIT_RESTART) => { log("Neustart"); continue; }
            Ok(s) => log(&format!("Unerwartet beendet ({s}), starte neu")),
            Err(e) => log(&format!("Start fehlgeschlagen: {e}")),
        }
        // Bei Dauerfehlern seltener versuchen.
        delay = if started.elapsed() > Duration::from_secs(60) { 2 } else { (delay * 2).min(60) };
        thread::sleep(Duration::from_secs(delay));
    }
}
