use crate::{airplay::AirPlay, app_dir, bluetooth::Bluetooth, log, EXIT_QUIT, EXIT_RESTART};
use std::{fs, sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender}, thread, time::Duration};
use tray_icon::{menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem}, Icon, TrayIconBuilder};
use windows::Win32::{System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED}, UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, SetTimer, TranslateMessage, MSG}};

#[derive(Clone, Copy, PartialEq)]
enum Mode { Bluetooth, AirPlay }

enum Command { Use(Mode), Stop }

/// Arbeitet im Hintergrund, damit das Menü beim Verbinden nicht hängt.
fn worker(commands: Receiver<Command>, status: Sender<String>, mut mode: Mode) {
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    let mut bluetooth = Bluetooth::default();
    let mut airplay = AirPlay::default();
    loop {
        let text = match mode { Mode::Bluetooth => bluetooth.tick(), Mode::AirPlay => airplay.tick() };
        let _ = status.send(text);
        match commands.recv_timeout(Duration::from_secs(2)) {
            Ok(Command::Use(new)) => {
                if new != mode { bluetooth.disconnect(); airplay.stop(); mode = new; }
            }
            Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    bluetooth.disconnect();
    airplay.stop();
}

/// Symbole aus icons/make.ps1: Bluetooth-Zeichen auf Blau, AirPlay auf Grün.
fn icon(mode: Mode) -> Result<Icon, tray_icon::BadIcon> {
    let pixels: &[u8] = match mode { Mode::Bluetooth => include_bytes!("../icons/bt.rgba"), Mode::AirPlay => include_bytes!("../icons/air.rgba") };
    Icon::from_rgba(pixels.to_vec(), 64, 64)
}

pub fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let mode_file = app_dir().join("mode.txt");
    let mut mode = match fs::read_to_string(&mode_file) { Ok(s) if s.trim() == "wlan" => Mode::AirPlay, _ => Mode::Bluetooth };

    let title_item = MenuItem::new(concat!("AirTooth ", env!("CARGO_PKG_VERSION")), false, None);
    let status_item = MenuItem::new("Starte …", false, None);
    let bt_item = CheckMenuItem::new("Bluetooth", true, mode == Mode::Bluetooth, None);
    let air_item = CheckMenuItem::new("AirPlay (WLAN)", true, mode == Mode::AirPlay, None);
    let restart_item = MenuItem::new("Neu starten", true, None);
    let quit_item = MenuItem::new("Beenden", true, None);
    let menu = Menu::new();
    menu.append_items(&[&title_item, &PredefinedMenuItem::separator(), &status_item, &PredefinedMenuItem::separator(), &bt_item, &air_item, &PredefinedMenuItem::separator(), &restart_item, &quit_item])?;
    let tray = TrayIconBuilder::new().with_menu(Box::new(menu)).with_icon(icon(mode)?).with_tooltip("AirTooth").build()?;

    let (command_tx, command_rx) = channel();
    let (status_tx, status_rx) = channel();
    let handle = thread::spawn(move || worker(command_rx, status_tx, mode));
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
        let chosen = if event.id == *bt_item.id() { Mode::Bluetooth } else if event.id == *air_item.id() { Mode::AirPlay } else { continue };
        mode = chosen;
        bt_item.set_checked(mode == Mode::Bluetooth);
        air_item.set_checked(mode == Mode::AirPlay);
        tray.set_icon(Some(icon(mode)?))?;
        fs::write(&mode_file, if mode == Mode::AirPlay { "wlan" } else { "bluetooth" })?;
        command_tx.send(Command::Use(mode))?;
    };
    let _ = command_tx.send(Command::Stop);
    let _ = handle.join();
    Ok(code)
}
