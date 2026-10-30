use crate::core::config;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashMap;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

#[derive(Default)]
pub struct KeybindManager {
    pub capturing_feature: Option<String>,
    pub capturing_menu_key: bool,
    prev_key_states: HashMap<u32, bool>,
}

static KEYBINDS: Lazy<Mutex<KeybindManager>> = Lazy::new(|| Mutex::new(KeybindManager::default()));

pub fn is_capturing() -> bool {
    let kb = KEYBINDS.lock();
    kb.capturing_feature.is_some() || kb.capturing_menu_key
}

pub fn start_capture_feature(feature_id: &str) {
    let mut kb = KEYBINDS.lock();
    kb.capturing_feature = Some(feature_id.to_string());
    kb.capturing_menu_key = false;
}

pub fn start_capture_menu_key() {
    let mut kb = KEYBINDS.lock();
    kb.capturing_menu_key = true;
    kb.capturing_feature = None;
}

pub fn is_capturing_feature(feature_id: &str) -> bool {
    let kb = KEYBINDS.lock();
    kb.capturing_feature.as_deref() == Some(feature_id)
}

pub fn is_capturing_menu_key() -> bool {
    KEYBINDS.lock().capturing_menu_key
}

pub fn cancel_capture() {
    let mut kb = KEYBINDS.lock();
    kb.capturing_feature = None;
    kb.capturing_menu_key = false;
}

/// Called from WndProc on WM_KEYUP when capturing a keybind
pub fn on_key_up_capture(vk: u32) -> bool {
    let mut kb = KEYBINDS.lock();
    if kb.capturing_menu_key {
        kb.capturing_menu_key = false;
        if vk != 0x1B {
            // Escape cancels and keeps current menu key
            config::write(|c| c.menu_toggle_vk = vk);
        }
        return true;
    }

    if let Some(feat_id) = kb.capturing_feature.take() {
        config::write(|c| {
            if vk == 0x1B || vk == 0x08 {
                // Escape or Backspace clears the hotkey
                c.feature_hotkeys.remove(&feat_id);
            } else {
                c.feature_hotkeys.insert(feat_id, vk);
            }
        });
        return true;
    }

    false
}

/// Polls edge-triggered feature hotkeys when menu is closed
pub fn poll_triggered_hotkeys(menu_open: bool) -> Vec<String> {
    if menu_open || is_capturing() {
        return Vec::new();
    }

    let bindings = config::read(|c| c.feature_hotkeys.clone());
    if bindings.is_empty() {
        return Vec::new();
    }

    let mut triggered = Vec::new();
    let mut kb = KEYBINDS.lock();

    for (feat_id, vk) in bindings {
        if vk == 0 {
            continue;
        }
        let down = unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 };
        let was_down = kb.prev_key_states.insert(vk, down).unwrap_or(false);
        if down && !was_down {
            triggered.push(feat_id);
        }
    }

    triggered
}

pub fn vk_name(vk: u32) -> String {
    match vk {
        0 => "None".to_string(),
        0x01 => "M1".to_string(),
        0x02 => "M2".to_string(),
        0x04 => "M3".to_string(),
        0x05 => "M4".to_string(),
        0x06 => "M5".to_string(),
        0x08 => "Backspace".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x10 | 0xA0 | 0xA1 => "Shift".to_string(),
        0x11 | 0xA2 | 0xA3 => "Ctrl".to_string(),
        0x12 | 0xA4 | 0xA5 => "Alt".to_string(),
        0x14 => "CapsLock".to_string(),
        0x1B => "Esc".to_string(),
        0x20 => "Space".to_string(),
        0x21 => "PgUp".to_string(),
        0x22 => "PgDn".to_string(),
        0x23 => "End".to_string(),
        0x24 => "Home".to_string(),
        0x25 => "Left".to_string(),
        0x26 => "Up".to_string(),
        0x27 => "Right".to_string(),
        0x28 => "Down".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x30..=0x39 => format!("{}", (vk as u8) as char),
        0x41..=0x5A => format!("{}", (vk as u8) as char),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        _ => format!("0x{:02X}", vk),
    }
}

