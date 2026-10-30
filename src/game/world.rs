use crate::game::schema::player_fields;
use crate::il2cpp::api::{find_class, read_obj_field, read_obj_field_any, read_static_field};
use crate::il2cpp::types::{Il2CppArrayHeader, Il2CppClass};
use crate::memory::ptr::{is_unity_object_alive, is_valid_address, read_val};
use std::sync::atomic::{AtomicUsize, Ordering};

static GAME_PLAYER_OWNER_CLASS: AtomicUsize = AtomicUsize::new(0);

fn game_player_owner_class() -> *mut Il2CppClass {
    let cur = GAME_PLAYER_OWNER_CLASS.load(Ordering::Relaxed);
    if cur != 0 {
        return cur as *mut Il2CppClass;
    }
    let k = find_class("EFT", "GamePlayerOwner");
    if !k.is_null() {
        GAME_PLAYER_OWNER_CLASS.store(k as usize, Ordering::Relaxed);
    }
    k
}

/// Returns the local EFT.Player instance pointer if valid and alive in a raid.
pub fn local_player() -> Option<usize> {
    let gpo = game_player_owner_class();
    if gpo.is_null() {
        return None;
    }
    unsafe {
        let my_player = read_static_field::<usize>(gpo, "_myPlayer").or_else(|| {
            let sf = (*gpo).static_fields as usize;
            read_val::<usize>(sf)
        })?;
        if !is_unity_object_alive(my_player) {
            return None;
        }
        if read_obj_field_any::<bool>(my_player, player_fields::DESTROYED).unwrap_or(false) {
            return None;
        }
        Some(my_player)
    }
}

/// Returns the active EFT.GameWorld instance if in an active raid.
pub fn game_world() -> Option<usize> {
    let player = local_player()?;
    unsafe {
        let gw = read_obj_field_any::<usize>(player, player_fields::GAME_WORLD)?;
        if is_unity_object_alive(gw) {
            Some(gw)
        } else {
            None
        }
    }
}

pub fn is_in_game() -> bool {
    game_world().is_some()
}

pub fn is_alive() -> bool {
    let Some(player) = local_player() else {
        return false;
    };
    if !is_in_game() {
        return false;
    }
    unsafe {
        let corpse = read_obj_field_any::<usize>(player, player_fields::CORPSE).unwrap_or(0);
        corpse == 0
    }
}

/// Returns all alive players in the current GameWorld (including local player and bots).
pub fn all_alive_players() -> Vec<usize> {
    let Some(gw) = game_world() else {
        return Vec::new();
    };
    unsafe {
        let Some(list_ptr) = read_obj_field::<usize>(gw, "AllAlivePlayersList") else {
            return Vec::new();
        };
        if !is_valid_address(list_ptr) {
            return Vec::new();
        }
        // System.Collections.Generic.List<T>: _items at +0x10, _size at +0x18
        let items_arr = read_obj_field::<usize>(list_ptr, "_items")
            .or_else(|| read_val::<usize>(list_ptr + 0x10))
            .unwrap_or(0);
        let size = read_obj_field::<i32>(list_ptr, "_size")
            .or_else(|| read_val::<i32>(list_ptr + 0x18))
            .unwrap_or(0);

        if !is_valid_address(items_arr) || size <= 0 {
            return Vec::new();
        }

        let header = &*(items_arr as *const Il2CppArrayHeader);
        let count = (size as usize).min(header.max_length).min(512);
        let data_base = items_arr + std::mem::size_of::<Il2CppArrayHeader>();

        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            if let Some(p) = read_val::<usize>(data_base + i * std::mem::size_of::<usize>()) {
                if is_unity_object_alive(p) {
                    out.push(p);
                }
            }
        }
        out
    }
}

