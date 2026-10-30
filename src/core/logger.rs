use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use windows::core::w;
use windows::Win32::System::Console::{AllocConsole, GetConsoleWindow, SetConsoleTitleW};
use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOW};

static LOG_FILE: Lazy<Mutex<Option<File>>> = Lazy::new(|| Mutex::new(None));

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("DankEFT");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn init() {
    unsafe {
        let _ = AllocConsole();
        let _ = SetConsoleTitleW(w!("Dank EFT - Debug Console"));
        let hwnd = GetConsoleWindow();
        if !hwnd.0.is_null() {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }

    let log_path = config_dir().join("eftlog.log");
    if let Ok(file) = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&log_path)
    {
        *LOG_FILE.lock() = Some(file);
    }

    crate::info!("Logger initialized at {:?}", log_path);
}

pub fn write_log(level: &str, msg: &str) {
    let line = format!("[DankEFT][{}] {}\n", level, msg);
    print!("{}", line);
    if let Some(ref mut file) = *LOG_FILE.lock() {
        let _ = file.write_all(line.as_bytes());
        let _ = file.flush();
    }
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::core::logger::write_log("INFO", &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::core::logger::write_log("WARN", &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::core::logger::write_log("ERROR", &format!($($arg)*))
    };
}

