use crate::core::{config, keybinds, state};
use crate::il2cpp::api::{resolve_method_code, write_obj_field};
use crate::memory::detour::Detour;
use crate::memory::ptr::is_valid_address;
use crate::ui;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, PostMessageW, SetWindowLongPtrW, GWLP_WNDPROC, WM_CHAR, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDBLCLK, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDBLCLK, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SETCURSOR, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDBLCLK, WM_XBUTTONDOWN, WM_XBUTTONUP,
    WNDPROC,
};

static ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static HOOKED_HWND: AtomicUsize = AtomicUsize::new(0);

static INPUT_UPDATE_DETOUR: Detour = Detour::new();
static INPUT_FIXED_UPDATE_DETOUR: Detour = Detour::new();

pub fn ensure_wndproc_installed(hwnd: HWND) {
    let raw = hwnd.0 as usize;
    if raw == 0 || HOOKED_HWND.load(Ordering::Acquire) == raw {
        return;
    }

    unsafe {
        let prev =
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc_detour as *const () as usize as isize);
        if prev != 0 {
            ORIG_WNDPROC.store(prev, Ordering::Release);
            HOOKED_HWND.store(raw, Ordering::Release);
            crate::info!("[input] Installed WndProc on HWND 0x{:X}", raw);
        }
    }
}

pub fn restore_wndproc() {
    let raw = HOOKED_HWND.swap(0, Ordering::AcqRel);
    let orig = ORIG_WNDPROC.swap(0, Ordering::AcqRel);
    if raw != 0 && orig != 0 {
        unsafe {
            let _ = SetWindowLongPtrW(HWND(raw as *mut _), GWLP_WNDPROC, orig);
        }
    }
}

unsafe extern "system" fn wndproc_detour(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let toggle_vk = config::read(|cfg| cfg.menu_toggle_vk);
    let vk = wparam.0 as u32;

    // Menu toggle: intercept on keydown so input never desyncs or leaks to EFT
    if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) && vk == toggle_vk {
        let open = state::toggle_menu();
        if !open {
            keybinds::cancel_capture();
        }
        // Notify Windows to refresh the window's cursor state immediately
        let _ = PostMessageW(
            hwnd,
            WM_SETCURSOR,
            WPARAM(hwnd.0 as usize),
            LPARAM((1 | ((WM_MOUSEMOVE as usize) << 16)) as isize),
        );
        return LRESULT(1);
    }

    if msg == WM_KEYUP || msg == WM_SYSKEYUP {
        if vk == toggle_vk {
            return LRESULT(1);
        }

        // Check if keybind capture is waiting for a key
        if keybinds::is_capturing() && keybinds::on_key_up_capture(vk) {
            return LRESULT(1);
        }
    }

    if state::is_menu_open() {
        ui::win32_input::process_wndproc(hwnd, msg, wparam, lparam);

        // Swallow mouse button/wheel & keyboard events so EFT doesn't click behind the menu or fire weapons,
        // while allowing WM_MOUSEMOVE / WM_SETCURSOR through so EFT's hardware/software cursor stays active.
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONUP
            | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_MBUTTONDBLCLK
            | WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL | WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP | WM_CHAR => {
                return LRESULT(1);
            }
            _ => {}
        }
    }

    let orig = ORIG_WNDPROC.load(Ordering::Acquire);
    if orig != 0 {
        let proc: WNDPROC = std::mem::transmute(orig);
        CallWindowProcW(proc, hwnd, msg, wparam, lparam)
    } else {
        LRESULT(0)
    }
}

pub fn install_il2cpp_input_hooks() {
    let update_addr = resolve_method_code("EFT.InputSystem", "InputManager", "Update", 0);
    let fixed_addr = resolve_method_code("EFT.InputSystem", "InputManager", "FixedUpdate", 0);

    unsafe {
        if update_addr != 0 {
            let _ = INPUT_UPDATE_DETOUR.create(update_addr, input_update_detour as *const ());
        }
        if fixed_addr != 0 {
            let _ = INPUT_FIXED_UPDATE_DETOUR
                .create(fixed_addr, input_fixed_update_detour as *const ());
        }
    }
}

unsafe extern "C" fn input_update_detour(this_ptr: usize, method: usize) {
    if state::UNITY_MAIN_THREAD_ID.load(Ordering::Relaxed) == 0 {
        state::UNITY_MAIN_THREAD_ID.store(GetCurrentThreadId(), Ordering::Relaxed);
    }

    let open = state::is_menu_open();
    if is_valid_address(this_ptr) {
        if open {
            // Use EFT's native ECursorResult::ShowCursor (2) and DeliverInputOnUpdates
            // so InputManager maintains cursor visibility while suppressing weapon/look handling,
            // without corrupting EFT's internal `_forceShowCursor` field.
            let _ = write_obj_field::<i32>(this_ptr, "_shouldLockCursor", 2);
            let _ = write_obj_field::<bool>(this_ptr, "DeliverInputOnUpdates", false);
        } else {
            let _ = write_obj_field::<bool>(this_ptr, "DeliverInputOnUpdates", true);
        }
    }

    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(INPUT_UPDATE_DETOUR.trampoline_ptr());
    orig(this_ptr, method);
}

unsafe extern "C" fn input_fixed_update_detour(this_ptr: usize, method: usize) {
    if state::is_menu_open() && is_valid_address(this_ptr) {
        let _ = write_obj_field::<i32>(this_ptr, "_shouldLockCursor", 2);
        return;
    }

    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(INPUT_FIXED_UPDATE_DETOUR.trampoline_ptr());
    orig(this_ptr, method);
}
