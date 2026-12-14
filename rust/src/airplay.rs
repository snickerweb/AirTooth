use crate::{app_dir, log};
use std::{os::windows::{io::AsRawHandle, process::CommandExt}, process::{Child, Command}, time::{Duration, Instant}};
use windows::{core::{BOOL, PWSTR}, Win32::{
    Foundation::{CloseHandle, HANDLE, HWND, LPARAM},
    System::{JobObjects::*, SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW}, Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION}},
    UI::{Shell::{Shell_NotifyIconW, NIM_DELETE, NOTIFYICONDATAW}, WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowThreadProcessId}},
}};

const EXE: &str = "uxplay-windows.exe";
const NO_WINDOW: u32 = 0x0800_0000;
/// Über Normal, damit der Ton neben einem Spiel nicht stottert.
const ABOVE_NORMAL: u32 = 0x0000_8000;

/// Job-Objekt: schließt man es (auch beim Absturz), enden Empfänger und Unterprozesse mit.
struct Job(HANDLE);
impl Drop for Job { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

#[derive(Default)]
pub struct AirPlay {
    running: Option<(Child, Job)>,
    last_start: Option<Instant>,
}

impl AirPlay {
    pub fn stop(&mut self) {
        if let Some((mut child, job)) = self.running.take() {
            hide_receiver_icon();
            drop(job);
            let _ = child.wait();
            log("AirPlay beendet");
        }
        self.last_start = None;
    }

    pub fn tick(&mut self) -> String {
        if let Some((child, _)) = &mut self.running {
            if matches!(child.try_wait(), Ok(None)) {
                hide_receiver_icon();
                return ready();
            }
            log("AirPlay-Empfänger wurde beendet");
            self.running = None;
        }
        if self.last_start.is_some_and(|t| t.elapsed() < Duration::from_secs(10)) {
            return "AirPlay: Neustart folgt".into();
        }
        self.last_start = Some(Instant::now());
        match start() {
            Ok(r) => { self.running = Some(r); log(&format!("AirPlay gestartet als {}", pc_name())); ready() }
            Err(e) => { log(&format!("AirPlay-Start fehlgeschlagen: {e}")); "AirPlay: Start fehlgeschlagen".into() }
        }
    }
}

fn ready() -> String { format!("AirPlay: bereit als {}", pc_name()) }

/// Aktueller PC-Name in seiner echten Schreibweise (COMPUTERNAME wäre nur Großbuchstaben).
fn pc_name() -> String {
    let mut buffer = [0u16; 256];
    let mut len = buffer.len() as u32;
    let ok = unsafe { GetComputerNameExW(ComputerNamePhysicalDnsHostname, Some(PWSTR(buffer.as_mut_ptr())), &mut len) }.is_ok();
    if ok { String::from_utf16_lossy(&buffer[..len as usize]) } else { std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()) }
}

/// Ton an die Zeitstempel des iPhones koppeln und die Verzögerung melden (Sekunden),
/// damit das iPhone sein Video passend verzögert. Eigene Werte: airplay.txt neben der exe.
const DEFAULT_OPTIONS: &str = "-async -al 0.45";

/// Schreibt die Argumente des Empfängers: PC-Name plus Optionen zur Synchronisation.
fn write_arguments() -> std::io::Result<()> {
    let Some(appdata) = std::env::var_os("APPDATA") else { return Ok(()) };
    let dir = std::path::PathBuf::from(appdata).join("leapbtw").join("uxplay-windows");
    let options = std::fs::read_to_string(app_dir().join("airplay.txt")).unwrap_or_else(|_| DEFAULT_OPTIONS.into());
    let options: Vec<&str> = options.split_whitespace().collect();
    let line = format!("-n {} -nh {}", pc_name(), options.join(" "));
    log(&format!("AirPlay-Argumente: {line}"));
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("arguments.txt"), line)
}

fn start() -> Result<(Child, Job), Box<dyn std::error::Error>> {
    // Reste eines früheren Laufs würden den Anschluss blockieren.
    let _ = Command::new("taskkill").args(["/F", "/T", "/IM", EXE]).creation_flags(NO_WINDOW).output();
    if let Err(e) = write_arguments() { log(&format!("Argumente nicht geschrieben: {e}")); }
    // Im Release-ZIP liegt "airplay" neben der exe, beim Bauen aus dem Quellcode eine Ebene darüber.
    let beside = app_dir().join("airplay");
    let dir = if beside.is_dir() { beside } else { app_dir().join("..").join("airplay") };
    let job = unsafe {
        let job = Job(CreateJobObjectW(None, None)?);
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, &info as *const _ as *const _, size_of_val(&info) as u32)?;
        job
    };
    let child = Command::new(dir.join(EXE)).current_dir(&dir).creation_flags(ABOVE_NORMAL).spawn()?;
    unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle()))? };
    Ok((child, job))
}

/// Entfernt das eigene Infoleisten-Symbol des Empfängers, damit nur unseres bleibt.
fn hide_receiver_icon() {
    unsafe { let _ = EnumWindows(Some(remove_icon), LPARAM(0)); }
}

unsafe extern "system" fn remove_icon(hwnd: HWND, _: LPARAM) -> BOOL {
    let mut class = [0u16; 128];
    let len = GetClassNameW(hwnd, &mut class) as usize;
    if String::from_utf16_lossy(&class[..len]).contains("TrayIconMessageWindow") && belongs_to_receiver(hwnd) {
        let data = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 0, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
    true.into()
}

unsafe fn belongs_to_receiver(hwnd: HWND) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
    let mut path = [0u16; 520];
    let mut len = path.len() as u32;
    let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len).is_ok();
    let _ = CloseHandle(process);
    ok && String::from_utf16_lossy(&path[..len as usize]).ends_with(EXE)
}
