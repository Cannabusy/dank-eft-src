use crate::game::functions::{camera_world_to_screen, screen_height};
use crate::il2cpp::api::{find_class, read_obj_field, read_static_field, runtime_class_init};
use crate::il2cpp::types::Vector3;
use crate::memory::ptr::{is_unity_object_alive, is_valid_address, read_val};
use std::sync::atomic::{AtomicUsize, Ordering};

static CAMERA_MANAGER_CLASS: AtomicUsize = AtomicUsize::new(0);

pub fn init() -> bool {
    let klass = find_class("EFT.CameraControl", "CameraManager");
    if klass.is_null() {
        crate::warn!("[camera] EFT.CameraControl.CameraManager class not found");
        return false;
    }
    runtime_class_init(klass);
    CAMERA_MANAGER_CLASS.store(klass as usize, Ordering::Release);
    crate::info!("[camera] Cached CameraManager class at {:p}", klass);
    true
}

pub fn get_fps_camera() -> usize {
    let mut klass_ptr = CAMERA_MANAGER_CLASS.load(Ordering::Relaxed);
    if klass_ptr == 0 {
        let k = find_class("EFT.CameraControl", "CameraManager");
        if !k.is_null() {
            klass_ptr = k as usize;
            CAMERA_MANAGER_CLASS.store(klass_ptr, Ordering::Relaxed);
        }
    }
    if !is_valid_address(klass_ptr) {
        return 0;
    }

    unsafe {
        let klass = klass_ptr as *mut crate::il2cpp::types::Il2CppClass;
        let sf = (*klass).static_fields as usize;
        if !is_valid_address(sf) {
            return 0;
        }
        let inst = read_static_field::<usize>(klass, "instance").unwrap_or_else(|| {
            read_val::<usize>(sf).unwrap_or(0)
        });
        if !is_valid_address(inst) {
            return 0;
        }
        let cam = read_obj_field::<usize>(inst, "<Camera>k__BackingField").unwrap_or(0);
        if is_unity_object_alive(cam) {
            cam
        } else {
            0
        }
    }
}

pub fn world_to_screen(world_pos: Vector3) -> Option<[f32; 2]> {
    let cam = get_fps_camera();
    if cam == 0 {
        return None;
    }
    unsafe {
        let sp = camera_world_to_screen(cam, world_pos)?;
        if sp.z <= 0.1 {
            return None;
        }
        let h = screen_height() as f32;
        Some([sp.x, h - sp.y])
    }
}

