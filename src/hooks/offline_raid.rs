use crate::core::state;
use crate::il2cpp::api::{
    get_method_code_from_class, read_obj_field, read_obj_field_any, resolve_method_any,
    resolve_method_code, write_obj_field, write_obj_field_any,
};
use crate::il2cpp::types::{Il2CppClass, Il2CppObject, Il2CppString};
use crate::memory::detour::Detour;
use crate::memory::ptr::{is_valid_address, read_val};
use std::sync::atomic::{AtomicUsize, Ordering};

static LOCATION_PANEL_SET_DETOUR: Detour = Detour::new();
static OFFLINE_UNAVAILABLE_DETOUR: Detour = Detour::new();
static READY_TO_MATCH_DETOUR: Detour = Detour::new();
static GAME_RECONNECT_DETOUR: Detour = Detour::new();
static NETWORK_MATCHING_DETOUR: Detour = Detour::new();
static LOAD_MAP_DATA_DETOUR: Detour = Detour::new();
static TRANSIT_DETOUR: Detour = Detour::new();

static FN_LOCAL_GAME_MATCHING: AtomicUsize = AtomicUsize::new(0);
static CACHED_LOCATIONS_ENTRIES: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct TimeAndWeatherSettings {
    is_random_time: bool,
    is_random_weather: bool,
    cloudiness_type: i32,
    rain_type: i32,
    wind_type: i32,
    fog_type: i32,
    time_flow_type: i32,
    hour_of_day: i32,
}

pub fn install() {
    unsafe {
        FN_LOCAL_GAME_MATCHING.store(
            resolve_method_any(&[
                ("EFT", "TarkovApplication", "LocalGameMatching", 2),
                ("EFT", "TarkovApplication", "LocalGameMatching", 1),
            ]),
            Ordering::Release,
        );

        let loc_set = resolve_method_code("EFT.UI", "LocationInfoPanel", "Set", 10);
        let _ = LOCATION_PANEL_SET_DETOUR.create_logged(
            "LocationInfoPanel::Set",
            loc_set,
            location_panel_set_detour as *const (),
            true,
        );

        let off_unavail = resolve_method_any(&[
            (
                "EFT.UI.Matchmaker",
                "MatchmakerOfflineRaidScreen",
                "IsTrainingUnavailableForLocation",
                0,
            ),
            (
                "EFT.UI.Matchmaker",
                "MatchmakerOfflineRaidScreen",
                "IsOfflineModeUnavailableForLocation",
                0,
            ),
        ]);
        let _ = OFFLINE_UNAVAILABLE_DETOUR.create_logged(
            "MatchmakerOfflineRaidScreen::IsTrainingUnavailableForLocation",
            off_unavail,
            offline_unavailable_detour as *const (),
            true,
        );

        let ready_match = resolve_method_code(
            "EFT",
            "TarkovApplication",
            "OnReadyToStartMatchingAsync",
            0,
        );
        let _ = READY_TO_MATCH_DETOUR.create_logged(
            "TarkovApplication::OnReadyToStartMatchingAsync",
            ready_match,
            ready_to_match_detour as *const (),
            true,
        );

        let game_recon = resolve_method_code("EFT", "TarkovApplication", "GameReconnect", 5);
        let _ = GAME_RECONNECT_DETOUR.create_logged(
            "TarkovApplication::GameReconnect",
            game_recon,
            game_reconnect_detour as *const (),
            false,
        );

        let net_match = resolve_method_code("EFT", "TarkovApplication", "NetworkGameMatching", 2);
        let _ = NETWORK_MATCHING_DETOUR.create_logged(
            "TarkovApplication::NetworkGameMatching",
            net_match,
            network_matching_detour as *const (),
            true,
        );

        let load_map = resolve_method_code("EFT", "TarkovApplication", "LoadMapAndData", 5);
        let _ = LOAD_MAP_DATA_DETOUR.create_logged(
            "TarkovApplication::LoadMapAndData",
            load_map,
            load_map_data_detour as *const (),
            true,
        );

        let transit = resolve_method_code("EFT", "LocalTransitController", "Transit", 5);
        let _ = TRANSIT_DETOUR.create_logged(
            "LocalTransitController::Transit",
            transit,
            local_transit_detour as *const (),
            false,
        );
    }
}

unsafe fn clear_local_raid_force_online(app_ptr: usize) {
    if !is_valid_address(app_ptr) {
        return;
    }
    if let Some(lrs) = read_obj_field::<usize>(app_ptr, "_localRaidSettings") {
        if is_valid_address(lrs) {
            if let Some(loc) = read_obj_field::<usize>(lrs, "selectedLocation") {
                if is_valid_address(loc) {
                    let _ = write_obj_field::<bool>(loc, "ForceOnlineRaidInPVE", false);
                }
            }
        }
    }
}

unsafe fn force_app_offline_settings(app_ptr: usize) {
    if !is_valid_address(app_ptr) {
        return;
    }

    clear_local_raid_force_online(app_ptr);

    if let Some(rs) = read_obj_field::<usize>(app_ptr, "_raidSettings") {
        if is_valid_address(rs) {
            let _ = write_obj_field::<bool>(rs, "IsPveOffline", true);
            // ERaidMode::Local = 1
            let _ = write_obj_field_any::<i32>(rs, &["_RaidMode", "_raidMode"], 1);
            if let Some(loc) =
                read_obj_field_any::<usize>(rs, &["_selectedLocation", "selectedLocation"])
            {
                if is_valid_address(loc) {
                    let _ = write_obj_field::<bool>(loc, "ForceOnlineRaidInPVE", false);
                }
            }
        }
    }
}

unsafe extern "C" fn location_panel_set_detour(
    this_ptr: usize,
    location: usize,
    chosen_side_type: i32,
    self_level: i32,
    min_player_level: i32,
    max_player_level: i32,
    unlocked_for_player: bool,
    session_mode: i32,
    matchmaker: usize,
    raid_settings: usize,
    session: usize,
    method: usize,
) {
    if is_valid_address(location) {
        let _ = write_obj_field::<bool>(location, "ForceOnlineRaidInPVE", false);
    }

    if is_valid_address(session) {
        let sess_klass = *(session as *const *mut Il2CppClass);
        let get_loc_fn = get_method_code_from_class(sess_klass, "get_LocationSettings", 0);
        if get_loc_fn != 0 {
            type FnGetLoc = unsafe extern "C" fn(usize, usize) -> usize;
            let f: FnGetLoc = std::mem::transmute(get_loc_fn);
            let loc_settings = f(session, 0);
            if is_valid_address(loc_settings) {
                if let Some(locations_dict) = read_obj_field::<usize>(loc_settings, "locations") {
                    if is_valid_address(locations_dict) {
                        if let Some(entries) =
                            read_obj_field_any::<usize>(locations_dict, &["_entries", "entries"])
                        {
                            if is_valid_address(entries) {
                                CACHED_LOCATIONS_ENTRIES.store(entries, Ordering::Release);
                            }
                        }
                    }
                }
            }
        }
    }

    type FnOrig = unsafe extern "C" fn(
        usize,
        usize,
        i32,
        i32,
        i32,
        i32,
        bool,
        i32,
        usize,
        usize,
        usize,
        usize,
    );
    let orig: FnOrig = std::mem::transmute(LOCATION_PANEL_SET_DETOUR.trampoline_ptr());
    orig(
        this_ptr,
        location,
        chosen_side_type,
        self_level,
        min_player_level,
        max_player_level,
        unlocked_for_player,
        session_mode,
        matchmaker,
        raid_settings,
        session,
        method,
    );
}

unsafe extern "C" fn offline_unavailable_detour(_this: usize, _method: usize) -> bool {
    false
}

unsafe extern "C" fn ready_to_match_detour(
    this_ptr: usize,
    method: usize,
) -> *mut Il2CppObject {
    if is_valid_address(this_ptr) {
        state::TARKOV_APPLICATION_PTR.store(this_ptr, Ordering::Relaxed);
        clear_local_raid_force_online(this_ptr);
    }

    type FnOrig = unsafe extern "C" fn(usize, usize) -> *mut Il2CppObject;
    let orig: FnOrig = std::mem::transmute(READY_TO_MATCH_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn game_reconnect_detour(
    this_ptr: usize,
    profile_id: usize,
    is_pet: bool,
    savage_profile: usize,
    can_escape: bool,
    in_transition: bool,
    method: usize,
) -> *mut Il2CppObject {
    if is_valid_address(this_ptr) {
        state::TARKOV_APPLICATION_PTR.store(this_ptr, Ordering::Relaxed);
        force_app_offline_settings(this_ptr);
    }

    if in_transition && is_valid_address(this_ptr) {
        let local_match = FN_LOCAL_GAME_MATCHING.load(Ordering::Relaxed);
        if local_match != 0 {
            let tws = read_obj_field::<usize>(this_ptr, "_raidSettings")
                .and_then(|rs| {
                    read_obj_field::<TimeAndWeatherSettings>(rs, "TimeAndWeatherSettings")
                })
                .unwrap_or_default();
            type FnLocalMatch = unsafe extern "C" fn(
                usize,
                TimeAndWeatherSettings,
                bool,
                *const std::ffi::c_void,
            ) -> *mut Il2CppObject;
            let f: FnLocalMatch = std::mem::transmute(local_match);
            return f(this_ptr, tws, true, std::ptr::null());
        }
    }

    type FnOrig =
        unsafe extern "C" fn(usize, usize, bool, usize, bool, bool, usize) -> *mut Il2CppObject;
    let orig: FnOrig = std::mem::transmute(GAME_RECONNECT_DETOUR.trampoline_ptr());
    orig(
        this_ptr,
        profile_id,
        is_pet,
        savage_profile,
        can_escape,
        in_transition,
        method,
    )
}

unsafe extern "C" fn network_matching_detour(
    this_ptr: usize,
    group_id: usize,
    match_type: i32,
    method: usize,
) -> *mut Il2CppObject {
    if is_valid_address(this_ptr) {
        state::TARKOV_APPLICATION_PTR.store(this_ptr, Ordering::Relaxed);
        clear_local_raid_force_online(this_ptr);
    }

    type FnOrig = unsafe extern "C" fn(usize, usize, i32, usize) -> *mut Il2CppObject;
    let orig: FnOrig = std::mem::transmute(NETWORK_MATCHING_DETOUR.trampoline_ptr());
    orig(this_ptr, group_id, match_type, method)
}

unsafe extern "C" fn load_map_data_detour(
    this_ptr: usize,
    scene_preset: usize,
    cancellation_token: usize,
    _is_local_game: bool,
    can_escape: bool,
    reset_raid_pools_before_init: bool,
    method: usize,
) -> *mut Il2CppObject {
    if is_valid_address(this_ptr) {
        state::TARKOV_APPLICATION_PTR.store(this_ptr, Ordering::Relaxed);
    }

    type FnOrig =
        unsafe extern "C" fn(usize, usize, usize, bool, bool, bool, usize) -> *mut Il2CppObject;
    let orig: FnOrig = std::mem::transmute(LOAD_MAP_DATA_DETOUR.trampoline_ptr());
    // Force isLocalGame = true
    orig(
        this_ptr,
        scene_preset,
        cancellation_token,
        true,
        can_escape,
        reset_raid_pools_before_init,
        method,
    )
}

unsafe extern "C" fn local_transit_detour(
    this_ptr: usize,
    point: usize,
    players_count: i32,
    hash: usize,
    visited: usize,
    player: usize,
    method: usize,
) -> *mut Il2CppObject {
    let ta = state::TARKOV_APPLICATION_PTR.load(Ordering::Relaxed);
    let mut entries = CACHED_LOCATIONS_ENTRIES.load(Ordering::Relaxed);
    if entries == 0 && is_valid_address(ta) {
        if let Some(rs) = read_obj_field::<usize>(ta, "_raidSettings") {
            if let Some(ls) = read_obj_field::<usize>(rs, "_locationSettings") {
                if let Some(loc_dict) = read_obj_field::<usize>(ls, "locations") {
                    if let Some(ent) =
                        read_obj_field_any::<usize>(loc_dict, &["_entries", "entries"])
                    {
                        if is_valid_address(ent) {
                            CACHED_LOCATIONS_ENTRIES.store(ent, Ordering::Release);
                            entries = ent;
                        }
                    }
                }
            }
        }
    }

    let mut new_location: usize = 0;
    if is_valid_address(point) && is_valid_address(entries) {
        if let Some(params) = read_obj_field::<usize>(point, "parameters") {
            for field_name in ["location", "target", "name"] {
                let Some(target_loc_str_ptr) = read_obj_field::<usize>(params, field_name) else {
                    continue;
                };
                let Some(target_loc_str) =
                    Il2CppString::to_rust_string(target_loc_str_ptr as *const Il2CppString)
                else {
                    continue;
                };
                if target_loc_str.is_empty() {
                    continue;
                }
                let len = read_val::<u32>(entries + 0x18).unwrap_or(0).min(128) as usize;
                for i in 0..len {
                    let entry_addr = entries + 0x20 + i * 0x18;
                    let hash_code = read_val::<i32>(entry_addr).unwrap_or(-1);
                    if hash_code < 0 {
                        continue;
                    }
                    let loc_obj = read_val::<usize>(entry_addr + 0x10).unwrap_or(0);
                    if !is_valid_address(loc_obj) {
                        continue;
                    }
                    if let Some(id_str_ptr) =
                        read_obj_field_any::<usize>(loc_obj, &["Id", "_Id"])
                    {
                        if let Some(id_str) =
                            Il2CppString::to_rust_string(id_str_ptr as *const Il2CppString)
                        {
                            if id_str.eq_ignore_ascii_case(&target_loc_str) {
                                new_location = loc_obj;
                                break;
                            }
                        }
                    }
                }
                if is_valid_address(new_location) {
                    break;
                }
            }
        }
    }

    let apply_dest = |loc: usize| {
        if is_valid_address(loc) {
            let _ = write_obj_field::<bool>(loc, "ForceOnlineRaidInPVE", false);
            let loc_id_ptr = read_obj_field_any::<usize>(loc, &["Id", "_Id"]).unwrap_or(0);
            if is_valid_address(this_ptr) {
                if let Some(ctrl_lrs) = read_obj_field::<usize>(this_ptr, "_localRaidSettings") {
                    let _ = write_obj_field::<usize>(ctrl_lrs, "selectedLocation", loc);
                    if is_valid_address(loc_id_ptr) {
                        let _ = write_obj_field::<usize>(ctrl_lrs, "location", loc_id_ptr);
                    }
                }
            }
            if is_valid_address(ta) {
                if let Some(lrs) = read_obj_field::<usize>(ta, "_localRaidSettings") {
                    let _ = write_obj_field::<usize>(lrs, "selectedLocation", loc);
                    if is_valid_address(loc_id_ptr) {
                        let _ = write_obj_field::<usize>(lrs, "location", loc_id_ptr);
                    }
                }
                if let Some(rs) = read_obj_field::<usize>(ta, "_raidSettings") {
                    let _ = write_obj_field_any::<usize>(
                        rs,
                        &["_selectedLocation", "selectedLocation"],
                        loc,
                    );
                    if is_valid_address(loc_id_ptr) {
                        let _ = write_obj_field::<usize>(rs, "LocationId", loc_id_ptr);
                    }
                    let _ = write_obj_field_any::<i32>(
                        rs,
                        &["<RaidMode>k__BackingField", "_RaidMode", "_raidMode"],
                        1,
                    );
                    let _ = write_obj_field::<bool>(rs, "IsPveOffline", true);
                    let _ = write_obj_field::<usize>(rs, "KeyId", 0);
                }
            }
        } else if is_valid_address(ta) {
            force_app_offline_settings(ta);
        }
    };

    apply_dest(new_location);

    type FnOrig =
        unsafe extern "C" fn(usize, usize, i32, usize, usize, usize, usize) -> *mut Il2CppObject;
    let orig: FnOrig = std::mem::transmute(TRANSIT_DETOUR.trampoline_ptr());
    let result = orig(
        this_ptr,
        point,
        players_count,
        hash,
        visited,
        player,
        method,
    );

    apply_dest(new_location);
    result
}

