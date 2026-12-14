use crate::log;
use std::time::{Duration, Instant};
use windows::{core::{Result, HSTRING}, Devices::Enumeration::DeviceInformation, Media::Audio::{AudioPlaybackConnection, AudioPlaybackConnectionOpenResultStatus as Status, AudioPlaybackConnectionState as State}};

#[derive(Default)]
pub struct Bluetooth {
    connection: Option<AudioPlaybackConnection>,
    name: String,
    failures: u32,
    next_try: Option<Instant>,
}

impl Bluetooth {
    pub fn disconnect(&mut self) {
        if let Some(c) = self.connection.take() { let _ = c.Close(); log("Bluetooth getrennt"); }
        self.failures = 0;
        self.next_try = None;
    }

    /// Hält die Verbindung offen und liefert den Status für das Symbol.
    pub fn tick(&mut self) -> String {
        if self.connection.as_ref().and_then(|c| c.State().ok()) == Some(State::Opened) {
            return format!("Bluetooth: verbunden mit {}", self.name);
        }
        if self.next_try.is_some_and(|t| Instant::now() < t) {
            return "Bluetooth: warte auf das iPhone".into();
        }
        match self.open() {
            Ok(true) => self.failures = 0,
            Ok(false) => self.failures += 1,
            Err(e) => { self.failures += 1; log(&format!("Bluetooth-Fehler: {e}")); }
        }
        self.next_try = Some(Instant::now() + Duration::from_secs((10 * (self.failures as u64 + 1)).min(60)));
        if self.failures == 0 { format!("Bluetooth: verbunden mit {}", self.name) } else { "Bluetooth: warte auf das iPhone".into() }
    }

    fn open(&mut self) -> Result<bool> {
        // Nur neu anlegen, wenn nötig: jedes Neuanlegen koppelt hörbar neu.
        if self.connection.is_none() || self.failures >= 3 {
            if let Some(c) = self.connection.take() { let _ = c.Close(); }
            self.failures = 0;
            let Some((id, name)) = find_device()? else { return Ok(false) };
            let connection = AudioPlaybackConnection::TryCreateFromId(&id)?;
            connection.Start()?;
            self.name = name;
            self.connection = Some(connection);
            log("Bluetooth-Verbindung neu angelegt");
        }
        let Some(c) = &self.connection else { return Ok(false) };
        let status = c.Open()?.Status()?;
        log(&format!("Bluetooth öffnen: {}", status.0));
        Ok(status == Status::Success)
    }
}

/// Bevorzugt ein Gerät mit "iPhone" im Namen, sonst das erste passende.
fn find_device() -> Result<Option<(HSTRING, String)>> {
    let devices = DeviceInformation::FindAllAsyncAqsFilter(&AudioPlaybackConnection::GetDeviceSelector()?)?.join()?;
    let mut first = None;
    for device in devices {
        let entry = (device.Id()?, device.Name()?.to_string_lossy());
        if entry.1.to_lowercase().contains("iphone") { return Ok(Some(entry)); }
        first.get_or_insert(entry);
    }
    Ok(first)
}
