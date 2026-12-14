use crate::{airplay::AirPlay, app_dir, bluetooth::Bluetooth, log, EXIT_QUIT, EXIT_RESTART};
use std::{fs, sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender}, thread, time::Duration};
use tray_icon::{menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem}, Icon, TrayIconBuilder};
use windows::Win32::{System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED}, UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, SetTimer, TranslateMessage, MSG}};

/// Welche Wege eingeschaltet sind; beide dürfen gleichzeitig laufen.
#[derive(Clone, Copy)]
struct Active { bluetooth: bool, airplay: bool }

impl Active {
    fn load(file: &std::path::Path) -> Self {
        match fs::read_to_string(file) {
            Ok(s) => Active { bluetooth: s.contains("bluetooth"), airplay: s.contains("wlan") },
            Err(_) => Active { bluetooth: true, airplay: false },
        }
    }

    fn text(self) -> &'static str {
        match (self.bluetooth, self.airplay) { (true, true) => "bluetooth wlan", (true, false) => "bluetooth", (false, true) => "wlan", _ => "aus" }
    }
}

enum Command { Use(Active), Stop }

/// Arbeitet im Hintergrund, damit das Menü beim Verbinden nicht hängt.
fn worker(commands: Receiver<Command>, status: Sender<String>, mut active: Active) {
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    let mut bluetooth = Bluetooth::default();
    let mut airplay = AirPlay::default();
    loop {
        let mut parts = Vec::new();
        if active.airplay { parts.push(airplay.tick()); }
        if active.bluetooth { parts.push(bluetooth.tick()); }
        let _ = status.send(if parts.is_empty() { "Alles ausgeschaltet".into() } else { parts.join(" · ") });
        match commands.recv_timeout(Duration::from_secs(2)) {
            Ok(Command::Use(new)) => {
                if !new.bluetooth { bluetooth.disconnect(); }
                if !new.airplay { airplay.stop(); }
                active = new;
            }
            Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    bluetooth.disconnect();
    airplay.stop();
}

/// Symbole aus icons/make.ps1: grün bei AirPlay, blau bei nur Bluetooth, grau wenn alles aus ist.
fn icon(active: Active) -> Result<Icon, tray_icon::BadIcon> {
    let pixels: &[u8] = if active.airplay { include_bytes!("../icons/air.rgba") } else { include_bytes!("../icons/bt.rgba") };
    let mut pixels = pixels.to_vec();
    if !active.airplay && !active.bluetooth {
        for p in pixels.chunks_exact_mut(4) {
            let grey = ((p[0] as u32 * 3 + p[1] as u32 * 6 + p[2] as u32) / 10) as u8;
            p[..3].fill(grey);
        }
    }
    Icon::from_rgba(pixels, 64, 64)
}

pub fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let mode_file = app_dir().join("mode.txt");
    let mut active = Active::load(&mode_file);

    let title_item = MenuItem::new(concat!("AirTooth ", env!("CARGO_PKG_VERSION")), false, None);
    let status_item = MenuItem::new("Starte …", false, None);
    let bt_item = CheckMenuItem::new("Bluetooth", true, active.bluetooth, None);
    let air_item = CheckMenuItem::new("AirPlay (WLAN)", true, active.airplay, None);
    let restart_item = MenuItem::new("Neu starten", true, None);
    let quit_item = MenuItem::new("Beenden", true, None);
    let menu = Menu::new();
    menu.append_items(&[&title_item, &PredefinedMenuItem::separator(), &status_item, &PredefinedMenuItem::separator(), &bt_item, &air_item, &PredefinedMenuItem::separator(), &restart_item, &quit_item])?;
    let tray = TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon(active)?).with_tooltip("AirTooth").build()?;

    let (command_tx, command_rx) = channel();
    let (status_tx, status_rx) = channel();
    let handle = thread::spawn(move || worker(command_rx, status_tx, active));
    log(concat!("AirTooth ", env!("CARGO_PKG_VERSION"), " gestartet"));

    unsafe { SetTimer(None, 0, 250, None) };
    let mut message = MSG::default();
    let mut shown = String::new();
    let code = loop {
        if !unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() { break EXIT_QUIT; }
        unsafe { let _ = TranslateMessage(&message); DispatchMessageW(&message); }

        if let Some(text) = status_rx.try_iter().last() {
            if text != shown {
                status_item.set_text(&text);
                tray.set_tooltip(Some(format!("AirTooth – {text}")))?;
                shown = text;
            }
        }
        if handle.is_finished() { return Err("Hintergrundarbeit unerwartet beendet".into()); }

        let Ok(event) = MenuEvent::receiver().try_recv() else { continue };
        if event.id == *quit_item.id() { break EXIT_QUIT; }
        if event.id == *restart_item.id() { break EXIT_RESTART; }
        if event.id != *bt_item.id() && event.id != *air_item.id() { continue; }
        // Der Haken schaltet beim Klick selbst um, hier wird er nur übernommen.
        active = Active { bluetooth: bt_item.is_checked(), airplay: air_item.is_checked() };
        tray.set_icon(Some(icon(active)?))?;
        fs::write(&mode_file, active.text())?;
        command_tx.send(Command::Use(active))?;
    };
    let _ = command_tx.send(Command::Stop);
    let _ = handle.join();
    Ok(code)
}
