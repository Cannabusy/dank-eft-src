use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

pub static MENU_OPEN: AtomicBool = AtomicBool::new(false);
pub static UNITY_MAIN_THREAD_ID: AtomicU32 = AtomicU32::new(0);
pub static GAME_WINDOW_HWND: AtomicUsize = AtomicUsize::new(0);
pub static FORCE_AUTO_ACCEPT_DELETE: AtomicBool = AtomicBool::new(false);
pub static TARKOV_APPLICATION_PTR: AtomicUsize = AtomicUsize::new(0);

pub fn is_menu_open() -> bool {
    MENU_OPEN.load(Ordering::Relaxed)
}

pub fn set_menu_open(open: bool) {
    MENU_OPEN.store(open, Ordering::Relaxed);
}

pub fn toggle_menu() -> bool {
    let prev = MENU_OPEN.fetch_xor(true, Ordering::SeqCst);
    !prev
}

