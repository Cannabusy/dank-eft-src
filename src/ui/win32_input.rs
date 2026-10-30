use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, Vec2};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, WM_CHAR, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDBLCLK, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_RBUTTONDBLCLK, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

struct InputState {
    events: Vec<Event>,
    pointer_pos: Pos2,
    start_time: Instant,
}

static INPUT_QUEUE: Lazy<Mutex<InputState>> = Lazy::new(|| {
    Mutex::new(InputState {
        events: Vec::with_capacity(64),
        pointer_pos: Pos2::new(0.0, 0.0),
        start_time: Instant::now(),
    })
});

fn current_modifiers() -> Modifiers {
    unsafe {
        let alt = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0;
        let ctrl = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RCONTROL.0 as i32) as u16 & 0x8000) != 0;
        let shift = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_LSHIFT.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RSHIFT.0 as i32) as u16 & 0x8000) != 0;

        Modifiers {
            alt,
            ctrl,
            shift,
            mac_cmd: false,
            command: ctrl,
        }
    }
}

fn vk_to_egui_key(vk: u32) -> Option<Key> {
    match vk {
        0x08 => Some(Key::Backspace),
        0x09 => Some(Key::Tab),
        0x0D => Some(Key::Enter),
        0x1B => Some(Key::Escape),
        0x20 => Some(Key::Space),
        0x21 => Some(Key::PageUp),
        0x22 => Some(Key::PageDown),
        0x23 => Some(Key::End),
        0x24 => Some(Key::Home),
        0x25 => Some(Key::ArrowLeft),
        0x26 => Some(Key::ArrowUp),
        0x27 => Some(Key::ArrowRight),
        0x28 => Some(Key::ArrowDown),
        0x2D => Some(Key::Insert),
        0x2E => Some(Key::Delete),
        0x30 => Some(Key::Num0),
        0x31 => Some(Key::Num1),
        0x32 => Some(Key::Num2),
        0x33 => Some(Key::Num3),
        0x34 => Some(Key::Num4),
        0x35 => Some(Key::Num5),
        0x36 => Some(Key::Num6),
        0x37 => Some(Key::Num7),
        0x38 => Some(Key::Num8),
        0x39 => Some(Key::Num9),
        0x41 => Some(Key::A),
        0x42 => Some(Key::B),
        0x43 => Some(Key::C),
        0x44 => Some(Key::D),
        0x45 => Some(Key::E),
        0x46 => Some(Key::F),
        0x47 => Some(Key::G),
        0x48 => Some(Key::H),
        0x49 => Some(Key::I),
        0x4A => Some(Key::J),
        0x4B => Some(Key::K),
        0x4C => Some(Key::L),
        0x4D => Some(Key::M),
        0x4E => Some(Key::N),
        0x4F => Some(Key::O),
        0x50 => Some(Key::P),
        0x51 => Some(Key::Q),
        0x52 => Some(Key::R),
        0x53 => Some(Key::S),
        0x54 => Some(Key::T),
        0x55 => Some(Key::U),
        0x56 => Some(Key::V),
        0x57 => Some(Key::W),
        0x58 => Some(Key::X),
        0x59 => Some(Key::Y),
        0x5A => Some(Key::Z),
        _ => None,
    }
}

pub fn process_wndproc(_hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) {
    let mut st = INPUT_QUEUE.lock();
    let modifiers = current_modifiers();

    match msg {
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let pos = Pos2::new(x, y);
            st.pointer_pos = pos;
            st.events.push(Event::PointerMoved(pos));
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            });
        }
        WM_LBUTTONUP => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            });
        }
        WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers,
            });
        }
        WM_RBUTTONUP => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: false,
                modifiers,
            });
        }
        WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Middle,
                pressed: true,
                modifiers,
            });
        }
        WM_MBUTTONUP => {
            let pos = st.pointer_pos;
            st.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Middle,
                pressed: false,
                modifiers,
            });
        }
        WM_MOUSEWHEEL => {
            let notches = ((wparam.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            st.events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(0.0, notches * 72.0),
                modifiers,
            });
        }
        WM_MOUSEHWHEEL => {
            let notches = ((wparam.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            st.events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(notches * 72.0, 0.0),
                modifiers,
            });
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if let Some(key) = vk_to_egui_key(wparam.0 as u32) {
                let repeat = (lparam.0 & (1 << 30)) != 0;
                st.events.push(Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat,
                    modifiers,
                });
            }
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if let Some(key) = vk_to_egui_key(wparam.0 as u32) {
                st.events.push(Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: false,
                    repeat: false,
                    modifiers,
                });
            }
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if !ch.is_control() {
                    st.events.push(Event::Text(ch.to_string()));
                }
            }
        }
        _ => {}
    }
}

pub fn take_raw_input(hwnd: HWND) -> (RawInput, [f32; 2]) {
    let mut width = 1920.0f32;
    let mut height = 1080.0f32;

    if !hwnd.0.is_null() {
        unsafe {
            let mut rc = RECT::default();
            if GetClientRect(hwnd, &mut rc).is_ok() {
                let w = (rc.right - rc.left) as f32;
                let h = (rc.bottom - rc.top) as f32;
                if w > 16.0 && h > 16.0 {
                    width = w;
                    height = h;
                }
            }
        }
    }

    let mut st = INPUT_QUEUE.lock();
    let events = std::mem::take(&mut st.events);
    let time = st.start_time.elapsed().as_secs_f64();

    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
        time: Some(time),
        modifiers: current_modifiers(),
        events,
        ..Default::default()
    };

    (raw, [width, height])
}

