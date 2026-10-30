use crate::il2cpp::api::{self, read_obj_field, resolve_method_code};
use crate::il2cpp::types::{
    Il2CppArrayHeader, Il2CppObject, Il2CppString, Quaternion, RaycastHit, Vector2, Vector3,
};
use crate::memory::ptr::{is_unity_object_alive, is_valid_address, read_val};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

static FN_PLAYER_TELEPORT: AtomicUsize = AtomicUsize::new(0);
static FN_PLAYER_KILL_ME: AtomicUsize = AtomicUsize::new(0);
static FN_PLAYER_GET_TRANSFORM: AtomicUsize = AtomicUsize::new(0);
static FN_PLAYER_GET_HEALTH_CTRL: AtomicUsize = AtomicUsize::new(0);
static FN_HEALTH_SET_DAMAGE_COEFF: AtomicUsize = AtomicUsize::new(0);
static FN_BIFACIAL_GET_POS: AtomicUsize = AtomicUsize::new(0);
static FN_BIFACIAL_GET_FORWARD: AtomicUsize = AtomicUsize::new(0);
static FN_BOT_OWNER_STOP_MOVE: AtomicUsize = AtomicUsize::new(0);
static FN_BOT_OWNER_SET_SPEED: AtomicUsize = AtomicUsize::new(0);
static FN_PLAYER_BODY_UPDATE_RENDERS: AtomicUsize = AtomicUsize::new(0);

static FN_TRANSFORM_GET_POS: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_SET_POS: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_GET_ROT: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_SET_ROT: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_GET_FORWARD: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_GET_RIGHT: AtomicUsize = AtomicUsize::new(0);
static FN_TRANSFORM_GET_UP: AtomicUsize = AtomicUsize::new(0);
static FN_COMPONENT_GET_TRANSFORM: AtomicUsize = AtomicUsize::new(0);
static FN_CAMERA_GET_MAIN: AtomicUsize = AtomicUsize::new(0);
static FN_CAMERA_GET_PIXEL_HEIGHT: AtomicUsize = AtomicUsize::new(0);
static FN_CAMERA_WORLD_TO_SCREEN: AtomicUsize = AtomicUsize::new(0);
static FN_SCREEN_GET_HEIGHT: AtomicUsize = AtomicUsize::new(0);
static FN_SCREEN_GET_WIDTH: AtomicUsize = AtomicUsize::new(0);
static FN_PHYSICS_RAYCAST: AtomicUsize = AtomicUsize::new(0);

static FN_MAGAZINE_FIRST_REAL_AMMO: AtomicUsize = AtomicUsize::new(0);
static FN_PWA_GET_CURRENT_AIMING_MOD: AtomicUsize = AtomicUsize::new(0);
static FN_LOCALIZED: AtomicUsize = AtomicUsize::new(0);
static FN_ITEM_TEMPLATE_SHORT_NAME_KEY: AtomicUsize = AtomicUsize::new(0);

static CACHED_COMPLETED_TASK: AtomicUsize = AtomicUsize::new(0);

pub fn init() {
    FN_PLAYER_TELEPORT.store(
        resolve_method_code("EFT", "Player", "Teleport", 2),
        Ordering::Release,
    );
    FN_PLAYER_KILL_ME.store(
        resolve_method_code("EFT", "Player", "KillMe", 2),
        Ordering::Release,
    );
    FN_PLAYER_GET_TRANSFORM.store(
        resolve_method_code("EFT", "Player", "get_Transform", 0),
        Ordering::Release,
    );
    FN_PLAYER_GET_HEALTH_CTRL.store(
        resolve_method_code("EFT", "Player", "get_ActiveHealthController", 0),
        Ordering::Release,
    );
    FN_HEALTH_SET_DAMAGE_COEFF.store(
        resolve_method_code("EFT.HealthSystem", "ActiveHealthController", "SetDamageCoeff", 1),
        Ordering::Release,
    );
    FN_BIFACIAL_GET_POS.store(
        resolve_method_code("EFT", "BifacialTransform", "get_position", 0),
        Ordering::Release,
    );
    FN_BIFACIAL_GET_FORWARD.store(
        resolve_method_code("EFT", "BifacialTransform", "get_forward", 0),
        Ordering::Release,
    );
    FN_BOT_OWNER_STOP_MOVE.store(
        resolve_method_code("EFT", "BotOwner", "StopMove", 0),
        Ordering::Release,
    );
    FN_BOT_OWNER_SET_SPEED.store(
        resolve_method_code("EFT", "BotOwner", "SetTargetMoveSpeed", 1),
        Ordering::Release,
    );
    FN_PLAYER_BODY_UPDATE_RENDERS.store(
        resolve_method_code("EFT", "PlayerBody", "UpdatePlayerRenders", 2),
        Ordering::Release,
    );

    FN_TRANSFORM_GET_POS.store(
        resolve_method_code("UnityEngine", "Transform", "get_position", 0),
        Ordering::Release,
    );
    FN_TRANSFORM_SET_POS.store(
        resolve_method_code("UnityEngine", "Transform", "set_position", 1),
        Ordering::Release,
    );
    FN_TRANSFORM_GET_ROT.store(
        resolve_method_code("UnityEngine", "Transform", "get_rotation", 0),
        Ordering::Release,
    );
    FN_TRANSFORM_SET_ROT.store(
        resolve_method_code("UnityEngine", "Transform", "set_rotation", 1),
        Ordering::Release,
    );
    FN_TRANSFORM_GET_FORWARD.store(
        resolve_method_code("UnityEngine", "Transform", "get_forward", 0),
        Ordering::Release,
    );
    FN_TRANSFORM_GET_RIGHT.store(
        resolve_method_code("UnityEngine", "Transform", "get_right", 0),
        Ordering::Release,
    );
    FN_TRANSFORM_GET_UP.store(
        resolve_method_code("UnityEngine", "Transform", "get_up", 0),
        Ordering::Release,
    );
    FN_COMPONENT_GET_TRANSFORM.store(
        resolve_method_code("UnityEngine", "Component", "get_transform", 0),
        Ordering::Release,
    );
    FN_CAMERA_GET_MAIN.store(
        resolve_method_code("UnityEngine", "Camera", "get_main", 0),
        Ordering::Release,
    );
    FN_CAMERA_GET_PIXEL_HEIGHT.store(
        resolve_method_code("UnityEngine", "Camera", "get_pixelHeight", 0),
        Ordering::Release,
    );
    FN_CAMERA_WORLD_TO_SCREEN.store(
        resolve_method_code("UnityEngine", "Camera", "WorldToScreenPoint", 1),
        Ordering::Release,
    );
    FN_SCREEN_GET_HEIGHT.store(
        resolve_method_code("UnityEngine", "Screen", "get_height", 0),
        Ordering::Release,
    );
    FN_SCREEN_GET_WIDTH.store(
        resolve_method_code("UnityEngine", "Screen", "get_width", 0),
        Ordering::Release,
    );
    FN_PHYSICS_RAYCAST.store(
        resolve_method_code("UnityEngine", "Physics", "Raycast", 5),
        Ordering::Release,
    );

    FN_MAGAZINE_FIRST_REAL_AMMO.store(
        resolve_method_code("EFT.InventoryLogic", "Magazine", "FirstRealAmmo", 0),
        Ordering::Release,
    );
    FN_PWA_GET_CURRENT_AIMING_MOD.store(
        resolve_method_code(
            "EFT.Animations",
            "ProceduralWeaponAnimation",
            "get_CurrentAimingMod",
            0,
        ),
        Ordering::Release,
    );
    FN_LOCALIZED.store(
        resolve_method_code("EFT", "LocalizationExtensions", "Localized", 2),
        Ordering::Release,
    );
    FN_ITEM_TEMPLATE_SHORT_NAME_KEY.store(
        resolve_method_code(
            "EFT.InventoryLogic",
            "ItemTemplate",
            "get_ShortNameLocalizationKey",
            0,
        ),
        Ordering::Release,
    );

    crate::info!("[game::functions] Resolved core EFT & UnityEngine functions");
}

pub fn get_completed_task() -> *mut Il2CppObject {
    let cached = CACHED_COMPLETED_TASK.load(Ordering::Relaxed);
    if cached != 0 {
        return cached as *mut Il2CppObject;
    }

    let task_klass = api::find_class("System.Threading.Tasks", "Task");
    if !task_klass.is_null() {
        api::runtime_class_init(task_klass);
    }

    let mi = api::method_info("System.Threading.Tasks", "Task", "get_CompletedTask", 0);
    if !mi.is_null() {
        unsafe {
            let task = api::invoke(mi, std::ptr::null_mut(), std::ptr::null_mut());
            if !task.is_null() {
                CACHED_COMPLETED_TASK.store(task as usize, Ordering::Release);
                return task;
            }
        }
    }

    // Fallback: read `<CompletedTask>k__BackingField` directly from Task.static_fields
    if !task_klass.is_null() {
        unsafe {
            if let Some(task_ptr) =
                api::read_static_field::<usize>(task_klass, "<CompletedTask>k__BackingField")
            {
                if is_valid_address(task_ptr) {
                    CACHED_COMPLETED_TASK.store(task_ptr, Ordering::Release);
                    return task_ptr as *mut Il2CppObject;
                }
            }
            let sf = (*task_klass).static_fields as usize;
            if is_valid_address(sf) {
                if let Some(task_ptr) = crate::memory::ptr::read_val::<usize>(sf) {
                    if is_valid_address(task_ptr) {
                        CACHED_COMPLETED_TASK.store(task_ptr, Ordering::Release);
                        return task_ptr as *mut Il2CppObject;
                    }
                }
            }
        }
    }

    std::ptr::null_mut()
}

pub unsafe fn player_teleport(player: usize, pos: Vector3, on_server_too: bool) {
    let addr = FN_PLAYER_TELEPORT.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(player) {
        type Fn = unsafe extern "C" fn(usize, Vector3, bool, usize);
        let f: Fn = std::mem::transmute(addr);
        f(player, pos, on_server_too, 0);
    }
}

pub unsafe fn player_kill_me(player: usize, collider_type: i32, damage: f32) {
    let addr = FN_PLAYER_KILL_ME.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(player) {
        type Fn = unsafe extern "C" fn(usize, i32, f32, usize);
        let f: Fn = std::mem::transmute(addr);
        f(player, collider_type, damage, 0);
    }
}

pub unsafe fn player_get_bifacial_transform(player: usize) -> usize {
    let addr = FN_PLAYER_GET_TRANSFORM.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(player) {
        type Fn = unsafe extern "C" fn(usize, usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        return f(player, 0);
    }
    0
}

pub unsafe fn player_get_active_health_controller(player: usize) -> usize {
    let addr = FN_PLAYER_GET_HEALTH_CTRL.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(player) {
        type Fn = unsafe extern "C" fn(usize, usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        return f(player, 0);
    }
    0
}

pub unsafe fn health_set_damage_coeff(health_ctrl: usize, coeff: f32) {
    let addr = FN_HEALTH_SET_DAMAGE_COEFF.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(health_ctrl) {
        type Fn = unsafe extern "C" fn(usize, f32, usize);
        let f: Fn = std::mem::transmute(addr);
        f(health_ctrl, coeff, 0);
    }
}

pub unsafe fn bifacial_get_position(bft: usize) -> Option<Vector3> {
    let addr = FN_BIFACIAL_GET_POS.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(bft) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(bft, 0));
    }
    None
}

pub unsafe fn bifacial_get_forward(bft: usize) -> Option<Vector3> {
    let addr = FN_BIFACIAL_GET_FORWARD.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(bft) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(bft, 0));
    }
    None
}

pub unsafe fn bot_owner_stop_move(bot_owner: usize) {
    let addr = FN_BOT_OWNER_STOP_MOVE.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(bot_owner) {
        type Fn = unsafe extern "C" fn(usize, usize);
        let f: Fn = std::mem::transmute(addr);
        f(bot_owner, 0);
    }
}

pub unsafe fn bot_owner_set_target_move_speed(bot_owner: usize, speed: f32) {
    let addr = FN_BOT_OWNER_SET_SPEED.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(bot_owner) {
        type Fn = unsafe extern "C" fn(usize, f32, usize);
        let f: Fn = std::mem::transmute(addr);
        f(bot_owner, speed, 0);
    }
}

pub unsafe fn player_body_update_renders(player_body: usize, point_of_view: i32, side: i32) {
    let addr = FN_PLAYER_BODY_UPDATE_RENDERS.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(player_body) {
        type Fn = unsafe extern "C" fn(usize, i32, i32, usize);
        let f: Fn = std::mem::transmute(addr);
        f(player_body, point_of_view, side, 0);
    }
}

pub unsafe fn component_get_transform(comp: usize) -> usize {
    let addr = FN_COMPONENT_GET_TRANSFORM.load(Ordering::Relaxed);
    if addr != 0 && is_unit_or_valid_component(comp) {
        type Fn = unsafe extern "C" fn(usize, usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        return f(comp, 0);
    }
    0
}

#[inline]
fn is_unit_or_valid_component(comp: usize) -> bool {
    is_unity_object_alive(comp)
}

pub unsafe fn transform_get_position(tr: usize) -> Option<Vector3> {
    let addr = FN_TRANSFORM_GET_POS.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(tr, 0));
    }
    None
}

pub unsafe fn transform_set_position(tr: usize, pos: Vector3) {
    let addr = FN_TRANSFORM_SET_POS.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, Vector3, usize);
        let f: Fn = std::mem::transmute(addr);
        f(tr, pos, 0);
    }
}

pub unsafe fn transform_get_rotation(tr: usize) -> Option<Quaternion> {
    let addr = FN_TRANSFORM_GET_ROT.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Quaternion;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(tr, 0));
    }
    None
}

pub unsafe fn transform_set_rotation(tr: usize, rot: Quaternion) {
    let addr = FN_TRANSFORM_SET_ROT.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, Quaternion, usize);
        let f: Fn = std::mem::transmute(addr);
        f(tr, rot, 0);
    }
}

pub unsafe fn transform_get_forward(tr: usize) -> Option<Vector3> {
    let addr = FN_TRANSFORM_GET_FORWARD.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(tr, 0));
    }
    None
}

pub unsafe fn transform_get_right(tr: usize) -> Option<Vector3> {
    let addr = FN_TRANSFORM_GET_RIGHT.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(tr, 0));
    }
    None
}

pub unsafe fn transform_get_up(tr: usize) -> Option<Vector3> {
    let addr = FN_TRANSFORM_GET_UP.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(tr) {
        type Fn = unsafe extern "C" fn(usize, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(tr, 0));
    }
    None
}

pub unsafe fn physics_raycast(
    origin: Vector3,
    direction: Vector3,
    hit_info: &mut RaycastHit,
    max_distance: f32,
    layer_mask: i32,
) -> bool {
    let addr = FN_PHYSICS_RAYCAST.load(Ordering::Relaxed);
    if addr != 0 {
        type Fn =
            unsafe extern "C" fn(Vector3, Vector3, *mut RaycastHit, f32, i32, *const c_void) -> bool;
        let f: Fn = std::mem::transmute(addr);
        return f(
            origin,
            direction,
            hit_info as *mut RaycastHit,
            max_distance,
            layer_mask,
            std::ptr::null(),
        );
    }
    false
}

pub unsafe fn camera_world_to_screen(camera: usize, world_pos: Vector3) -> Option<Vector3> {
    let addr = FN_CAMERA_WORLD_TO_SCREEN.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(camera) {
        type Fn = unsafe extern "C" fn(usize, Vector3, usize) -> Vector3;
        let f: Fn = std::mem::transmute(addr);
        return Some(f(camera, world_pos, 0));
    }
    None
}

pub unsafe fn screen_height() -> i32 {
    let addr = FN_SCREEN_GET_HEIGHT.load(Ordering::Relaxed);
    if addr != 0 {
        type Fn = unsafe extern "C" fn(usize) -> i32;
        let f: Fn = std::mem::transmute(addr);
        return f(0);
    }
    1080
}

pub unsafe fn screen_width() -> i32 {
    let addr = FN_SCREEN_GET_WIDTH.load(Ordering::Relaxed);
    if addr != 0 {
        type Fn = unsafe extern "C" fn(usize) -> i32;
        let f: Fn = std::mem::transmute(addr);
        return f(0);
    }
    1920
}

pub unsafe fn camera_get_main() -> usize {
    let addr = FN_CAMERA_GET_MAIN.load(Ordering::Relaxed);
    if addr != 0 {
        type Fn = unsafe extern "C" fn(usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        let cam = f(0);
        if is_unity_object_alive(cam) {
            return cam;
        }
    }
    // Fallback via EFT.CameraControl.CameraManager singleton
    let cm_klass = api::find_class("EFT.CameraControl", "CameraManager");
    if !cm_klass.is_null() {
        let sf = (*cm_klass).static_fields as usize;
        if is_valid_address(sf) {
            if let Some(instance) =
                api::read_static_field::<usize>(cm_klass, "instance").or_else(|| read_val::<usize>(sf))
            {
                if is_valid_address(instance) {
                    if let Some(cam) = read_obj_field::<usize>(instance, "<Camera>k__BackingField") {
                        if is_unity_object_alive(cam) {
                            return cam;
                        }
                    }
                }
            }
        }
    }
    0
}

pub unsafe fn camera_get_pixel_height(camera: usize) -> i32 {
    let addr = FN_CAMERA_GET_PIXEL_HEIGHT.load(Ordering::Relaxed);
    if addr != 0 && is_unity_object_alive(camera) {
        type Fn = unsafe extern "C" fn(usize, usize) -> i32;
        let f: Fn = std::mem::transmute(addr);
        return f(camera, 0);
    }
    0
}

pub unsafe fn magazine_first_real_ammo(mag_item: usize) -> usize {
    let addr = FN_MAGAZINE_FIRST_REAL_AMMO.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(mag_item) {
        type Fn = unsafe extern "C" fn(usize, usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        return f(mag_item, 0);
    }
    0
}

pub unsafe fn pwa_get_current_aiming_mod(pwa: usize) -> usize {
    let addr = FN_PWA_GET_CURRENT_AIMING_MOD.load(Ordering::Relaxed);
    if addr != 0 && is_valid_address(pwa) {
        type Fn = unsafe extern "C" fn(usize, usize) -> usize;
        let f: Fn = std::mem::transmute(addr);
        return f(pwa, 0);
    }
    0
}

static LOCALIZED_STRING_CACHE: Lazy<Mutex<HashMap<String, String>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub unsafe fn localize_il2cpp_string(key_ptr: *const Il2CppString) -> Option<String> {
    if !crate::memory::ptr::is_valid_ptr(key_ptr) {
        return None;
    }
    let raw_key = Il2CppString::to_rust_string(key_ptr)?;
    if raw_key.is_empty() {
        return None;
    }
    if let Some(cached) = LOCALIZED_STRING_CACHE.lock().get(&raw_key) {
        return Some(cached.clone());
    }

    let addr = FN_LOCALIZED.load(Ordering::Relaxed);
    if addr != 0 {
        type Fn =
            unsafe extern "C" fn(*const Il2CppString, usize, usize) -> *const Il2CppString;
        let f: Fn = std::mem::transmute(addr);
        let loc_ptr = f(key_ptr, 0, 0);
        if let Some(s) = Il2CppString::to_rust_string(loc_ptr) {
            if !s.is_empty() {
                LOCALIZED_STRING_CACHE.lock().insert(raw_key, s.clone());
                return Some(s);
            }
        }
    }
    LOCALIZED_STRING_CACHE
        .lock()
        .insert(raw_key.clone(), raw_key.clone());
    Some(raw_key)
}

static SHORT_NAME_CACHE: Lazy<Mutex<HashMap<usize, String>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub unsafe fn item_template_short_name(tmpl: usize) -> Option<String> {
    if !is_valid_address(tmpl) {
        return None;
    }
    if let Some(cached) = SHORT_NAME_CACHE.lock().get(&tmpl) {
        return if cached.is_empty() {
            None
        } else {
            Some(cached.clone())
        };
    }

    let addr = FN_ITEM_TEMPLATE_SHORT_NAME_KEY.load(Ordering::Relaxed);
    let mut resolved = String::new();
    if addr != 0 {
        type Fn = unsafe extern "C" fn(usize, usize) -> *const Il2CppString;
        let f: Fn = std::mem::transmute(addr);
        let key = f(tmpl, 0);
        if let Some(loc) = localize_il2cpp_string(key) {
            resolved = loc;
        }
    }
    if resolved.is_empty() {
        if let Some(name_ptr) = read_obj_field::<*const Il2CppString>(tmpl, "ShortName")
            .or_else(|| read_obj_field::<*const Il2CppString>(tmpl, "_name"))
        {
            if let Some(s) = Il2CppString::to_rust_string(name_ptr) {
                resolved = s;
            }
        }
    }

    SHORT_NAME_CACHE.lock().insert(tmpl, resolved.clone());
    if resolved.is_empty() {
        None
    } else {
        Some(resolved)
    }
}

pub unsafe fn get_scope_zoom(player: usize) -> f32 {
    if !is_valid_address(player) {
        return 1.0;
    }
    let Some(hands) = read_obj_field::<usize>(player, "_handsController") else {
        return 1.0;
    };
    if !is_valid_address(hands) {
        return 1.0;
    }
    let mut klass = *(hands as *const *mut crate::il2cpp::types::Il2CppClass);
    let mut is_firearm = false;
    while is_valid_address(klass as usize) {
        if let Some(cname) = api::class_get_name(klass) {
            if cname.contains("Firearm") {
                is_firearm = true;
                break;
            }
        }
        klass = (*klass)._1.parent;
    }
    if !is_firearm {
        return 1.0;
    }

    if !read_obj_field::<bool>(hands, "_isAiming").unwrap_or(false) {
        return 1.0;
    }

    let Some(pwa) = read_obj_field::<usize>(player, "<ProceduralWeaponAnimation>k__BackingField")
    else {
        return 1.0;
    };
    let sight = pwa_get_current_aiming_mod(pwa);
    if !is_valid_address(sight) {
        return 1.0;
    }
    let Some(scope_tmpl) = read_obj_field::<usize>(sight, "_template") else {
        return 1.0;
    };
    if !is_valid_address(scope_tmpl) {
        return 1.0;
    }

    let ret_zoom = read_obj_field::<f32>(sight, "ScopeZoomValue").unwrap_or(0.0);
    if ret_zoom > 0.001 {
        if let Some(min_max_fov) = read_obj_field::<Vector3>(scope_tmpl, "MinMaxFov") {
            let z = min_max_fov.x / ret_zoom;
            if z.is_finite() && z > 0.1 {
                return z;
            }
        }
    }
    1.0
}

pub unsafe fn world_to_screen_scaled(
    camera: usize,
    world_pos: Vector3,
    zoom: f32,
) -> Option<Vector2> {
    let sp = camera_world_to_screen(camera, world_pos)?;
    if sp.z <= 0.0 {
        return None;
    }

    let sw = screen_width().max(1) as f32;
    let sh = screen_height().max(1) as f32;
    let pix_h = camera_get_pixel_height(camera);
    let scale = if pix_h > 0 { sh / (pix_h as f32) } else { 1.0 };

    let mut x = sp.x * scale;
    let mut y = sh - (sp.y * scale);

    if zoom > 1.0 {
        let cx = sw * 0.5;
        let cy = sh * 0.5;
        x = (x - cx) * zoom + cx;
        y = (y - cy) * zoom + cy;
    }

    if !(0.0..=sw).contains(&x) || !(0.0..=sh).contains(&y) {
        return None;
    }
    Some(Vector2 { x, y })
}

pub const BONE_PATHS: &[&str] = &[
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanNeck/Base HumanHead",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanNeck",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1",
    "Root_Joint/Base HumanPelvis",
];

pub const SKELETON_UNIQUE_BONES: &[&str] = &[
    "Root_Joint/Base HumanPelvis",
    "Root_Joint/Base HumanPelvis/Base HumanLThigh1",
    "Root_Joint/Base HumanPelvis/Base HumanLThigh1/Base HumanLThigh2",
    "Root_Joint/Base HumanPelvis/Base HumanLThigh1/Base HumanLThigh2/Base HumanLCalf",
    "Root_Joint/Base HumanPelvis/Base HumanLThigh1/Base HumanLThigh2/Base HumanLCalf/Base HumanLFoot",
    "Root_Joint/Base HumanPelvis/Base HumanLThigh1/Base HumanLThigh2/Base HumanLCalf/Base HumanLFoot/Base HumanLToe",
    "Root_Joint/Base HumanPelvis/Base HumanRThigh1",
    "Root_Joint/Base HumanPelvis/Base HumanRThigh1/Base HumanRThigh2",
    "Root_Joint/Base HumanPelvis/Base HumanRThigh1/Base HumanRThigh2/Base HumanRCalf",
    "Root_Joint/Base HumanPelvis/Base HumanRThigh1/Base HumanRThigh2/Base HumanRCalf/Base HumanRFoot",
    "Root_Joint/Base HumanPelvis/Base HumanRThigh1/Base HumanRThigh2/Base HumanRCalf/Base HumanRFoot/Base HumanRToe",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanNeck",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanNeck/Base HumanHead",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanLCollarbone",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanLCollarbone/Base HumanLUpperarm/Base HumanLForearm1",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanLCollarbone/Base HumanLUpperarm/Base HumanLForearm1/Base HumanLForearm2",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanLCollarbone/Base HumanLUpperarm/Base HumanLForearm1/Base HumanLForearm2/Base HumanLForearm3",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanLCollarbone/Base HumanLUpperarm/Base HumanLForearm1/Base HumanLForearm2/Base HumanLForearm3/Base HumanLPalm",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanRCollarbone",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanRCollarbone/Base HumanRUpperarm/Base HumanRForearm1",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanRCollarbone/Base HumanRUpperarm/Base HumanRForearm1/Base HumanRForearm2",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanRCollarbone/Base HumanRUpperarm/Base HumanRForearm1/Base HumanRForearm2/Base HumanRForearm3",
    "Root_Joint/Base HumanPelvis/Base HumanSpine1/Base HumanSpine2/Base HumanSpine3/Base HumanRibcage/Base HumanRCollarbone/Base HumanRUpperarm/Base HumanRForearm1/Base HumanRForearm2/Base HumanRForearm3/Base HumanRPalm",
];

pub const SKELETON_EDGES: &[(usize, usize)] = &[
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (0, 6),
    (6, 7),
    (7, 8),
    (8, 9),
    (9, 10),
    (0, 11),
    (11, 12),
    (12, 13),
    (13, 14),
    (14, 15),
    (13, 16),
    (16, 17),
    (17, 18),
    (18, 19),
    (19, 20),
    (13, 21),
    (21, 22),
    (22, 23),
    (23, 24),
    (24, 25),
];

#[repr(C)]
#[derive(Copy, Clone)]
struct DictEntryRef {
    hash_code: i32,
    next: i32,
    key: *const Il2CppString,
    value: usize,
}

static BONE_INDEX_CACHE: Lazy<Mutex<HashMap<String, usize>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

unsafe fn get_bone_dict_entries(player: usize) -> Option<(usize, usize)> {
    if !is_valid_address(player) {
        return None;
    }
    let player_body = read_obj_field::<usize>(player, "_playerBody")?;
    if !is_valid_address(player_body) {
        return None;
    }
    let root_joint = read_obj_field::<usize>(player_body, "SkeletonRootJoint")?;
    if !is_valid_address(root_joint) {
        return None;
    }
    let bone_dict = read_obj_field::<usize>(root_joint, "Bones")?;
    if !is_valid_address(bone_dict) {
        return None;
    }
    let entries_arr = read_obj_field::<usize>(bone_dict, "_entries")?;
    if !is_valid_address(entries_arr) {
        return None;
    }
    let header = &*(entries_arr as *const Il2CppArrayHeader);
    let count = header.max_length.min(500);
    if count == 0 {
        return None;
    }
    let data_base = entries_arr + std::mem::size_of::<Il2CppArrayHeader>();
    Some((data_base, count))
}

unsafe fn find_bone_index(data_base: usize, count: usize, bone_name: &str) -> Option<usize> {
    if let Some(&idx) = BONE_INDEX_CACHE.lock().get(bone_name) {
        if idx < count {
            let entry_addr = data_base + idx * std::mem::size_of::<DictEntryRef>();
            if let Some(entry) = read_val::<DictEntryRef>(entry_addr) {
                if entry.hash_code >= 0 && is_unity_object_alive(entry.value) {
                    return Some(idx);
                }
            }
        }
    }

    for i in 0..count {
        let entry_addr = data_base + i * std::mem::size_of::<DictEntryRef>();
        let Some(entry) = read_val::<DictEntryRef>(entry_addr) else {
            break;
        };
        if entry.hash_code < 0 || !is_unity_object_alive(entry.value) {
            continue;
        }
        if let Some(key_str) = Il2CppString::to_rust_string(entry.key) {
            if key_str == bone_name {
                BONE_INDEX_CACHE.lock().insert(bone_name.to_string(), i);
                return Some(i);
            }
        }
    }
    None
}

pub unsafe fn player_get_bone_pos(player: usize, bone_name: &str) -> Option<Vector3> {
    let (data_base, count) = get_bone_dict_entries(player)?;
    let idx = find_bone_index(data_base, count, bone_name)?;
    let entry_addr = data_base + idx * std::mem::size_of::<DictEntryRef>();
    let entry = read_val::<DictEntryRef>(entry_addr)?;
    if entry.hash_code < 0 || !is_unity_object_alive(entry.value) {
        return None;
    }
    // Diz.Skinning.Skeleton.Bones values are UnityEngine.Transform* (NOT BifacialTransform*)
    let pos = transform_get_position(entry.value)?;
    if pos.x == 0.0 && pos.y == 0.0 && pos.z == 0.0 {
        return None;
    }
    Some(pos)
}

pub unsafe fn player_get_skeleton_screen_points(
    player: usize,
    camera: usize,
    zoom: f32,
) -> Option<[Option<Vector2>; 26]> {
    let (data_base, count) = get_bone_dict_entries(player)?;
    let mut pts = [None; 26];
    for (b_idx, &bone_name) in SKELETON_UNIQUE_BONES.iter().enumerate() {
        let Some(entry_idx) = find_bone_index(data_base, count, bone_name) else {
            continue;
        };
        let entry_addr = data_base + entry_idx * std::mem::size_of::<DictEntryRef>();
        let Some(entry) = read_val::<DictEntryRef>(entry_addr) else {
            continue;
        };
        if entry.hash_code < 0 || !is_unity_object_alive(entry.value) {
            continue;
        }
        if let Some(world_pos) = transform_get_position(entry.value) {
            if world_pos.x == 0.0 && world_pos.y == 0.0 && world_pos.z == 0.0 {
                continue;
            }
            pts[b_idx] = world_to_screen_scaled(camera, world_pos, zoom);
        }
    }
    Some(pts)
}


