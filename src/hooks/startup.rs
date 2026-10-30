use crate::core::{config, state};
use crate::game::{functions, world};
use crate::il2cpp::api::{
    find_class, find_nested_class, find_nested_class_by_prefix, get_method_code_from_class,
    read_obj_field, read_static_field, resolve_method_code, write_obj_field,
};
use crate::il2cpp::types::Il2CppObject;
use crate::memory::detour::Detour;
use crate::memory::ptr::{is_unity_object_alive, is_valid_address, read_val, write_val};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use windows::Win32::System::Threading::GetCurrentThreadId;

// Anticheat & BattlEye Validation Hooks
static VALIDATE_AC_DETOUR: Detour = Detour::new();
static RUN_VALIDATE_AC_DETOUR: Detour = Detour::new();
static AC_OP_RUN_DETOUR: Detour = Detour::new();
static VALIDATE_AC_MOVENEXT_DETOUR: Detour = Detour::new();
static RUN_VALIDATION_MOVENEXT_DETOUR: Detour = Detour::new();
static MIPMAP_CHECK_DETOUR: Detour = Detour::new();
static BE_REQUEST_RESTART_DETOUR: Detour = Detour::new();
static BE_SEND_PACKET_DETOUR: Detour = Detour::new();

// Error Screen & Null-Guard Hooks
static SHOW_ERROR_SCREEN_DETOUR: Detour = Detour::new();
static OPEN_NEXT_ERROR_DETOUR: Detour = Detour::new();
static REMOVE_HTML_DETOUR: Detour = Detour::new();

// Engine Stability & Quality-of-Life Hooks
static EYEBURN_DETOUR: Detour = Detour::new();
static RIGIDBODY_SET_VEL_DETOUR: Detour = Detour::new();
static WS_LOGGER_DETOUR: Detour = Detour::new();
static AFK_START_DETOUR: Detour = Detour::new();
static AFK_QUIT_DETOUR: Detour = Detour::new();
static CHAR_SELECT_SHOW_DETOUR: Detour = Detour::new();

static FN_RB_IS_KINEMATIC: AtomicUsize = AtomicUsize::new(0);
static FN_SLOT_VIEW_PRESSED: AtomicUsize = AtomicUsize::new(0);
static LAZY_MOVENEXT_DONE: AtomicBool = AtomicBool::new(false);
static PERIODIC_TICK_COUNTER: AtomicUsize = AtomicUsize::new(0);
static LAST_NEUTERED_BE_INSTANCE: AtomicUsize = AtomicUsize::new(0);

pub fn install() {
    unsafe {
        // 1. TarkovApplication & AnticheatValidationOperation
        let val_ac = resolve_method_code("EFT", "TarkovApplication", "ValidateAnticheat", 0);
        let _ = VALIDATE_AC_DETOUR.create_logged(
            "TarkovApplication::ValidateAnticheat",
            val_ac,
            validate_anticheat_detour as *const (),
            true,
        );

        let run_val_ac = resolve_method_code("EFT", "TarkovApplication", "RunValidateAnticheat", 0);
        let _ = RUN_VALIDATE_AC_DETOUR.create_logged(
            "TarkovApplication::RunValidateAnticheat",
            run_val_ac,
            run_validate_anticheat_detour as *const (),
            true,
        );

        let ac_op_run =
            resolve_method_code("EFT", "AnticheatValidationOperation", "RunValidation", 2);
        let _ = AC_OP_RUN_DETOUR.create_logged(
            "AnticheatValidationOperation::RunValidation",
            ac_op_run,
            ac_op_run_validation_detour as *const (),
            true,
        );

        let mipmap = resolve_method_code(
            "",
            "AnticheatMipMapChecker",
            "CheckMipMapCorrectness",
            0,
        );
        let _ = MIPMAP_CHECK_DETOUR.create_logged(
            "AnticheatMipMapChecker::CheckMipMapCorrectness",
            mipmap,
            check_mipmap_detour as *const (),
            false,
        );

        // 2. BattlEye static callbacks
        let be_restart = resolve_method_code("BattlEye", "BEClient", "PfnRequestRestartStatic", 1);
        let _ = BE_REQUEST_RESTART_DETOUR.create_logged(
            "BEClient::PfnRequestRestartStatic",
            be_restart,
            be_request_restart_detour as *const (),
            true,
        );
        let be_packet = resolve_method_code("BattlEye", "BEClient", "PfnSendPacketStatic", 2);
        let _ = BE_SEND_PACKET_DETOUR.create_logged(
            "BEClient::PfnSendPacketStatic",
            be_packet,
            be_send_packet_detour as *const (),
            true,
        );

        // 3. PreloaderUI Error Screen suppression & StringExtensions.RemoveHtml null guard
        let show_err = resolve_method_code("EFT.UI", "PreloaderUI", "ShowErrorScreen", 3);
        let _ = SHOW_ERROR_SCREEN_DETOUR.create_logged(
            "PreloaderUI::ShowErrorScreen",
            show_err,
            show_error_screen_detour as *const (),
            false,
        );
        let next_err = resolve_method_code("EFT.UI", "PreloaderUI", "OpenNextErrorScreen", 0);
        let _ = OPEN_NEXT_ERROR_DETOUR.create_logged(
            "PreloaderUI::OpenNextErrorScreen",
            next_err,
            open_next_error_detour as *const (),
            false,
        );
        let rem_html = resolve_method_code("EFT", "StringExtensions", "RemoveHtml", 1);
        let _ = REMOVE_HTML_DETOUR.create_logged(
            "StringExtensions::RemoveHtml",
            rem_html,
            remove_html_detour as *const (),
            false,
        );

        // 4. Stability hooks (EyeBurn thread guard, kinematic Rigidbody velocity guard, WebSocket logger)
        let eyeburn = resolve_method_code("", "EyeBurn", "ClearEyeBurnRT", 0);
        let _ = EYEBURN_DETOUR.create_logged(
            "EyeBurn::ClearEyeBurnRT",
            eyeburn,
            eyeburn_clear_detour as *const (),
            false,
        );

        FN_RB_IS_KINEMATIC.store(
            resolve_method_code("UnityEngine", "Rigidbody", "get_isKinematic", 0),
            Ordering::Release,
        );
        let rb_vel = resolve_method_code("UnityEngine", "Rigidbody", "set_velocity", 1);
        let _ = RIGIDBODY_SET_VEL_DETOUR.create_logged(
            "Rigidbody::set_velocity",
            rb_vel,
            rigidbody_set_vel_detour as *const (),
            false,
        );

        let ws_log = resolve_method_code("WebSocketSharp", "Logger", "output", 2);
        let _ = WS_LOGGER_DETOUR.create_logged(
            "WebSocketSharp.Logger::output",
            ws_log,
            ws_logger_output_detour as *const (),
            false,
        );

        // 5. AFKMonitor & Skip Profile Select
        let afk_start = resolve_method_code("EFT", "AFKMonitor", "Start", 0);
        let _ = AFK_START_DETOUR.create_logged(
            "AFKMonitor::Start",
            afk_start,
            noop_this_detour as *const (),
            false,
        );
        let afk_quit = resolve_method_code("EFT", "AFKMonitor", "TryQuitApplication", 0);
        let _ = AFK_QUIT_DETOUR.create_logged(
            "AFKMonitor::TryQuitApplication",
            afk_quit,
            noop_this_detour as *const (),
            false,
        );

        let char_show =
            resolve_method_code("EFT.UI", "CharacterSelectionScreen", "Show", 1);
        let _ = CHAR_SELECT_SHOW_DETOUR.create_logged(
            "CharacterSelectionScreen::Show",
            char_show,
            char_select_show_detour as *const (),
            false,
        );

        try_resolve_lazy_movenext();
    }
}

pub fn tick_periodic() {
    let tick = PERIODIC_TICK_COUNTER.fetch_add(1, Ordering::Relaxed);
    if tick % 60 != 0 {
        return;
    }
    try_resolve_lazy_movenext();
    neuter_battleye_instance();
}

fn try_resolve_lazy_movenext() {
    if LAZY_MOVENEXT_DONE.load(Ordering::Relaxed) {
        return;
    }

    unsafe {
        if !VALIDATE_AC_MOVENEXT_DETOUR.is_active() {
            let mut nested =
                find_nested_class("EFT", "<ValidateAnticheat>d__112", "TarkovApplication");
            if nested.is_null() {
                let ta_klass = find_class("EFT", "TarkovApplication");
                if !ta_klass.is_null() {
                    nested = find_nested_class_by_prefix(ta_klass, "<ValidateAnticheat>");
                }
            }
            let addr = get_method_code_from_class(nested, "MoveNext", 0);
            if addr != 0 {
                let _ = VALIDATE_AC_MOVENEXT_DETOUR
                    .create(addr, validate_ac_movenext_detour as *const ());
            }
        }

        if !RUN_VALIDATION_MOVENEXT_DETOUR.is_active() {
            let mut nested = find_nested_class(
                "EFT",
                "<RunValidation>d__10",
                "AnticheatValidationOperation",
            );
            if nested.is_null() {
                let op_klass = find_class("EFT", "AnticheatValidationOperation");
                if !op_klass.is_null() {
                    nested = find_nested_class_by_prefix(op_klass, "<RunValidation>");
                }
            }
            let addr = get_method_code_from_class(nested, "MoveNext", 0);
            if addr != 0 {
                let _ = RUN_VALIDATION_MOVENEXT_DETOUR
                    .create(addr, run_validation_movenext_detour as *const ());
            }
        }

        if VALIDATE_AC_MOVENEXT_DETOUR.is_active() && RUN_VALIDATION_MOVENEXT_DETOUR.is_active() {
            LAZY_MOVENEXT_DONE.store(true, Ordering::Relaxed);
        }
    }
}

unsafe fn set_ac_op_succeed(op_ptr: usize) {
    if !is_valid_address(op_ptr) {
        return;
    }
    if !write_obj_field::<bool>(op_ptr, "<Succeed>k__BackingField", true) {
        let _ = write_val::<bool>(op_ptr + 0x18, true);
    }
}

fn neuter_battleye_instance() {
    unsafe {
        let be_klass = find_class("BattlEye", "BEClient");
        if be_klass.is_null() {
            return;
        }
        if let Some(instance) = read_static_field::<usize>(be_klass, "Instance") {
            if is_valid_address(instance)
                && LAST_NEUTERED_BE_INSTANCE.load(Ordering::Relaxed) != instance
            {
                if let Some(game_data) = read_obj_field::<usize>(instance, "_beClientGameData") {
                    if is_valid_address(game_data) {
                        let _ = write_obj_field::<usize>(game_data, "pfnRequestRestart", 0);
                        let _ = write_obj_field::<usize>(game_data, "pfnDisconnectPeer", 0);
                        LAST_NEUTERED_BE_INSTANCE.store(instance, Ordering::Relaxed);
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn validate_anticheat_detour(
    _this: usize,
    _method: usize,
) -> *mut Il2CppObject {
    functions::get_completed_task()
}

unsafe extern "C" fn run_validate_anticheat_detour(
    _this: usize,
    _method: usize,
) -> *mut Il2CppObject {
    functions::get_completed_task()
}

unsafe extern "C" fn ac_op_run_validation_detour(
    this_ptr: usize,
    _arg1: usize,
    _arg2: usize,
    _method: usize,
) -> *mut Il2CppObject {
    try_resolve_lazy_movenext();
    set_ac_op_succeed(this_ptr);
    functions::get_completed_task()
}

unsafe extern "C" fn validate_ac_movenext_detour(this_ptr: usize, method: usize) {
    if is_valid_address(this_ptr) {
        // Pre-patch `<anticheatValidationOperation>5__2` at state machine offset +0x28
        if let Some(op_ptr) = read_val::<usize>(this_ptr + 0x28) {
            set_ac_op_succeed(op_ptr);
        }
    }

    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(VALIDATE_AC_MOVENEXT_DETOUR.trampoline_ptr());
    orig(this_ptr, method);

    if is_valid_address(this_ptr) {
        // Post-patch `<anticheatValidationOperation>5__2` at state machine offset +0x28
        if let Some(op_ptr) = read_val::<usize>(this_ptr + 0x28) {
            set_ac_op_succeed(op_ptr);
        }
    }
}

unsafe extern "C" fn run_validation_movenext_detour(this_ptr: usize, method: usize) {
    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(RUN_VALIDATION_MOVENEXT_DETOUR.trampoline_ptr());
    orig(this_ptr, method);

    if is_valid_address(this_ptr) {
        // Patch `<>4__this` (AnticheatValidationOperation*) at state machine offset +0x20
        if let Some(op_ptr) = read_val::<usize>(this_ptr + 0x20) {
            set_ac_op_succeed(op_ptr);
        }
    }
}

unsafe extern "C" fn check_mipmap_detour(_method: usize) -> bool {
    true
}

unsafe extern "C" fn be_request_restart_detour(_reason: i32, _method: usize) {}

unsafe extern "C" fn be_send_packet_detour(
    packet: *const c_void,
    length: i32,
    method: usize,
) {
    if world::is_in_game() {
        return;
    }
    type FnOrig = unsafe extern "C" fn(*const c_void, i32, usize);
    let orig: FnOrig = std::mem::transmute(BE_SEND_PACKET_DETOUR.trampoline_ptr());
    orig(packet, length, method);
}

unsafe extern "C" fn show_error_screen_detour(
    _this: usize,
    _arg1: usize,
    _arg2: usize,
    _arg3: usize,
    _method: usize,
) -> *mut Il2CppObject {
    functions::get_completed_task()
}

unsafe extern "C" fn open_next_error_detour(
    _this: usize,
    _method: usize,
) -> *mut Il2CppObject {
    functions::get_completed_task()
}

unsafe extern "C" fn remove_html_detour(source: usize, method: usize) -> usize {
    if source == 0 {
        return 0;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> usize;
    let orig: FnOrig = std::mem::transmute(REMOVE_HTML_DETOUR.trampoline_ptr());
    orig(source, method)
}

unsafe extern "C" fn eyeburn_clear_detour(this_ptr: usize, method: usize) {
    let main_tid = state::UNITY_MAIN_THREAD_ID.load(Ordering::Relaxed);
    if main_tid != 0 && GetCurrentThreadId() != main_tid {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(EYEBURN_DETOUR.trampoline_ptr());
    orig(this_ptr, method);
}

unsafe extern "C" fn rigidbody_set_vel_detour(
    this_ptr: usize,
    vel: *const c_void,
    method: usize,
) {
    if !is_unity_object_alive(this_ptr) {
        return;
    }
    let is_kin_fn = FN_RB_IS_KINEMATIC.load(Ordering::Relaxed);
    if is_kin_fn != 0 {
        type FnIsKin = unsafe extern "C" fn(usize, usize) -> bool;
        let f: FnIsKin = std::mem::transmute(is_kin_fn);
        if f(this_ptr, 0) {
            return;
        }
    }
    type FnOrig = unsafe extern "C" fn(usize, *const c_void, usize);
    let orig: FnOrig = std::mem::transmute(RIGIDBODY_SET_VEL_DETOUR.trampoline_ptr());
    orig(this_ptr, vel, method);
}

unsafe extern "C" fn ws_logger_output_detour(
    this_ptr: usize,
    data: usize,
    level: i32,
    method: usize,
) {
    // LogLevel::Trace = 0, Debug = 1
    if level <= 1 {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, i32, usize);
    let orig: FnOrig = std::mem::transmute(WS_LOGGER_DETOUR.trampoline_ptr());
    orig(this_ptr, data, level, method);
}

unsafe extern "C" fn noop_this_detour(_this: usize, _method: usize) {}

unsafe extern "C" fn char_select_show_detour(
    this_ptr: usize,
    controller: usize,
    method: usize,
) {
    type FnOrig = unsafe extern "C" fn(usize, usize, usize);
    let orig: FnOrig = std::mem::transmute(CHAR_SELECT_SHOW_DETOUR.trampoline_ptr());
    orig(this_ptr, controller, method);

    if !config::read(|cfg| cfg.player.skip_profile_select) {
        return;
    }

    if is_unity_object_alive(this_ptr) {
        if let Some(pve_slot) = read_obj_field::<usize>(this_ptr, "_pveSlotView") {
            if is_unity_object_alive(pve_slot) {
                let mut fn_addr = FN_SLOT_VIEW_PRESSED.load(Ordering::Relaxed);
                if fn_addr == 0 {
                    let k = *(pve_slot as *const *mut crate::il2cpp::types::Il2CppClass);
                    fn_addr = get_method_code_from_class(k, "OnActionButtonPressed", 0);
                    if fn_addr != 0 {
                        FN_SLOT_VIEW_PRESSED.store(fn_addr, Ordering::Release);
                    }
                }
                if fn_addr != 0 {
                    type FnPress = unsafe extern "C" fn(usize, usize);
                    let press: FnPress = std::mem::transmute(fn_addr);
                    press(pve_slot, 0);
                    crate::info!("[SkipProfileSelect] Auto-selected PvE profile slot");
                }
            }
        }
    }
}

