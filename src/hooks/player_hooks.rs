use crate::core::{config, state};
use crate::features::player::third_person;
use crate::game::world;
use crate::il2cpp::api::{
    class_get_name, find_method_in_class, get_method_code_from_class, invoke, read_obj_field,
    read_obj_field_any, resolve_method_code, string_new,
};
use crate::il2cpp::types::{Il2CppClass, Il2CppString, MethodInfo, Vector2, Vector3};
use crate::memory::detour::Detour;
use crate::memory::ptr::{is_unity_object_alive, is_valid_address};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LSHIFT, VK_SHIFT};

// Survival & Hazard Hooks
static CHANGE_ENERGY_DETOUR: Detour = Detour::new();
static CHANGE_HYDRATION_DETOUR: Detour = Detour::new();
static HANDLE_FALL_DETOUR: Detour = Detour::new();
static BARBED_PENALTY_DETOUR: Detour = Detour::new();
static BARBED_DAMAGE_DETOUR: Detour = Detour::new();
static MINEFIELD_DAMAGE_DETOUR: Detour = Detour::new();
static MINEFIELD_EXPLODE_DETOUR: Detour = Detour::new();
static SNIPER_SHOOT_DETOUR: Detour = Detour::new();

// Stamina Hooks
static STAMINA_CONSUME_DETOUR: Detour = Detour::new();
static STAMINA_PROCESS_DETOUR: Detour = Detour::new();

// World & Utility Hooks
static DOOR_BREACH_DETOUR: Detour = Detour::new();
static GYM_QTE_DETOUR: Detour = Detour::new();
static LUCKY_SEARCH_DETOUR: Detour = Detour::new();
static SEARCH_IS_SEARCHED_DETOUR: Detour = Detour::new();
static SEARCH_UNKNOWN_ITEMS_DETOUR: Detour = Detour::new();
static ACTIVE_SEARCH_KNOWN_DETOUR: Detour = Detour::new();

// AI Ignore Hooks
static BOT_SPOTTED_DETOUR: Detour = Detour::new();
static BOT_LAST_SEE_DETOUR: Detour = Detour::new();
static BOT_SET_GOAL_ENEMY_DETOUR: Detour = Detour::new();

// Camera & Slo-Mo Audio Hooks
static CAM_LATE_UPDATE_DETOUR: Detour = Detour::new();
static AUDIO_SET_PITCH_DETOUR: Detour = Detour::new();
static AUDIO_PLAY_HELPER_DETOUR: Detour = Detour::new();
static AUDIO_PLAY_ONESHOT_DETOUR: Detour = Detour::new();

// Shift+Click Delete Hooks
static ITEM_VIEW_ON_CLICK_DETOUR: Detour = Detour::new();
static SHOW_MESSAGE_WINDOW_5_DETOUR: Detour = Detour::new();
static SHOW_MESSAGE_WINDOW_9_DETOUR: Detour = Detour::new();

// Streamer Mode Hooks
static STREAMER_AVAILABLE_DETOUR: Detour = Detour::new();
static STREAMER_IS_LOCAL_DETOUR: Detour = Detour::new();
static STREAMER_SETTING_ACTIVE_DETOUR: Detour = Detour::new();
static STREAMER_CORRECTED_NICK_DETOUR: Detour = Detour::new();
static STREAMER_EXT_NICK_DETOUR: Detour = Detour::new();

// Combat & Weapon Hooks
static NEW_RECOIL_DETOUR: Detour = Detour::new();
static WEAPON_ALLOW_MALFUNCTION_DETOUR: Detour = Detour::new();
static WEAPON_ALLOW_OVERHEAT_DETOUR: Detour = Detour::new();
static WEAPON_DURABILITY_LOSS_DETOUR: Detour = Detour::new();
static WEAPON_ON_SHOT_DETOUR: Detour = Detour::new();
static ARMOR_DURABILITY_DETOUR: Detour = Detour::new();
static ARMOR_EXPLOSION_DURABILITY_DETOUR: Detour = Detour::new();
static FIREARM_INITIATE_SHOT_DETOUR: Detour = Detour::new();

static FN_AUDIO_GET_PITCH: AtomicUsize = AtomicUsize::new(0);
static FN_ITEM_UI_GET_INSTANCE: AtomicUsize = AtomicUsize::new(0);
static MI_ITEM_UI_THROW_ITEM: AtomicUsize = AtomicUsize::new(0);
static FN_ACTION_INVOKE: AtomicUsize = AtomicUsize::new(0);

pub fn install() {
    unsafe {
        // 1. Health, Survival & World Hazards
        let chg_energy =
            resolve_method_code("EFT.HealthSystem", "ActiveHealthController", "ChangeEnergy", 1);
        let _ = CHANGE_ENERGY_DETOUR.create_logged(
            "ActiveHealthController::ChangeEnergy",
            chg_energy,
            change_energy_detour as *const (),
            false,
        );

        let chg_hydration = resolve_method_code(
            "EFT.HealthSystem",
            "ActiveHealthController",
            "ChangeHydration",
            1,
        );
        let _ = CHANGE_HYDRATION_DETOUR.create_logged(
            "ActiveHealthController::ChangeHydration",
            chg_hydration,
            change_hydration_detour as *const (),
            false,
        );

        let handle_fall =
            resolve_method_code("EFT.HealthSystem", "ActiveHealthController", "HandleFall", 1);
        let _ = HANDLE_FALL_DETOUR.create_logged(
            "ActiveHealthController::HandleFall",
            handle_fall,
            handle_fall_detour as *const (),
            false,
        );

        let barbed_pen = resolve_method_code("EFT.Interactive", "BarbedWire", "AddPenalty", 1);
        let _ = BARBED_PENALTY_DETOUR.create_logged(
            "BarbedWire::AddPenalty",
            barbed_pen,
            barbed_penalty_detour as *const (),
            false,
        );
        let barbed_dmg = resolve_method_code("EFT.Interactive", "BarbedWire", "ProceedDamage", 2);
        let _ = BARBED_DAMAGE_DETOUR.create_logged(
            "BarbedWire::ProceedDamage",
            barbed_dmg,
            barbed_damage_detour as *const (),
            false,
        );
        let mine_dmg =
            resolve_method_code("EFT.Interactive", "Minefield", "DealExplosionDamage", 4);
        let _ = MINEFIELD_DAMAGE_DETOUR.create_logged(
            "Minefield::DealExplosionDamage",
            mine_dmg,
            minefield_damage_detour as *const (),
            false,
        );
        let mine_exp = resolve_method_code("EFT.Interactive", "Minefield", "Explode", 2);
        let _ = MINEFIELD_EXPLODE_DETOUR.create_logged(
            "Minefield::Explode",
            mine_exp,
            minefield_explode_detour as *const (),
            false,
        );
        let sniper_shoot =
            resolve_method_code("EFT.Interactive", "SniperFiringZone", "Shoot", 4);
        let _ = SNIPER_SHOOT_DETOUR.create_logged(
            "SniperFiringZone::Shoot",
            sniper_shoot,
            sniper_shoot_detour as *const (),
            false,
        );

        // 2. Stamina
        let stam_consume = resolve_method_code("", "Stamina", "Consume", 2);
        let _ = STAMINA_CONSUME_DETOUR.create_logged(
            "Stamina::Consume",
            stam_consume,
            stamina_consume_detour as *const (),
            false,
        );
        let stam_process = resolve_method_code("", "Stamina", "Process", 1);
        let _ = STAMINA_PROCESS_DETOUR.create_logged(
            "Stamina::Process",
            stam_process,
            stamina_process_detour as *const (),
            false,
        );

        // 3. Doors, Gym, Search
        let breach = resolve_method_code("EFT.Interactive", "Door", "BreachSuccessRoll", 1);
        let _ = DOOR_BREACH_DETOUR.create_logged(
            "Door::BreachSuccessRoll",
            breach,
            door_breach_detour as *const (),
            false,
        );
        let gym = resolve_method_code("EFT.Hideout", "WorkoutBehaviour", "OnSingleQteFinished", 2);
        let _ = GYM_QTE_DETOUR.create_logged(
            "WorkoutBehaviour::OnSingleQteFinished",
            gym,
            gym_qte_detour as *const (),
            false,
        );
        let lucky = resolve_method_code(
            "EFT",
            "SkillManager",
            "get_AttentionEliteLuckySearchValue",
            0,
        );
        let _ = LUCKY_SEARCH_DETOUR.create_logged(
            "SkillManager::get_AttentionEliteLuckySearchValue",
            lucky,
            lucky_search_detour as *const (),
            false,
        );
        let is_searched = resolve_method_code("EFT", "PlayerSearchController", "IsSearched", 1);
        let _ = SEARCH_IS_SEARCHED_DETOUR.create_logged(
            "PlayerSearchController::IsSearched",
            is_searched,
            search_is_searched_detour as *const (),
            false,
        );
        let unk_items =
            resolve_method_code("EFT", "PlayerSearchController", "ContainsUnknownItems", 1);
        let _ = SEARCH_UNKNOWN_ITEMS_DETOUR.create_logged(
            "PlayerSearchController::ContainsUnknownItems",
            unk_items,
            search_unknown_items_detour as *const (),
            false,
        );
        let item_known = resolve_method_code("EFT", "ActiveSearchController", "IsItemKnown", 2);
        let _ = ACTIVE_SEARCH_KNOWN_DETOUR.create_logged(
            "ActiveSearchController::IsItemKnown",
            item_known,
            active_search_known_detour as *const (),
            false,
        );

        // 4. AI Ignore
        let spotted = resolve_method_code("EFT", "BotMemory", "Spotted", 3);
        let _ = BOT_SPOTTED_DETOUR.create_logged(
            "BotMemory::Spotted",
            spotted,
            bot_spotted_detour as *const (),
            false,
        );
        let last_see = resolve_method_code("EFT", "BotMemory", "SetLastTimeSeeEnemy", 0);
        let _ = BOT_LAST_SEE_DETOUR.create_logged(
            "BotMemory::SetLastTimeSeeEnemy",
            last_see,
            bot_last_see_detour as *const (),
            false,
        );
        let goal_enemy = resolve_method_code("EFT", "BotMemory", "set_GoalEnemy", 1);
        let _ = BOT_SET_GOAL_ENEMY_DETOUR.create_logged(
            "BotMemory::set_GoalEnemy",
            goal_enemy,
            bot_set_goal_enemy_detour as *const (),
            false,
        );

        // 5. Camera LateUpdate (Third Person) & Audio Pitch (Slo-Mo)
        let cam_late =
            resolve_method_code("EFT.CameraControl", "PlayerCameraController", "LateUpdate", 0);
        let _ = CAM_LATE_UPDATE_DETOUR.create_logged(
            "PlayerCameraController::LateUpdate",
            cam_late,
            cam_late_update_detour as *const (),
            false,
        );

        FN_AUDIO_GET_PITCH.store(
            resolve_method_code("UnityEngine", "AudioSource", "get_pitch", 0),
            Ordering::Release,
        );
        let audio_pitch = resolve_method_code("UnityEngine", "AudioSource", "set_pitch", 1);
        let _ = AUDIO_SET_PITCH_DETOUR.create_logged(
            "AudioSource::set_pitch",
            audio_pitch,
            audio_set_pitch_detour as *const (),
            false,
        );
        let audio_play = resolve_method_code("UnityEngine", "AudioSource", "PlayHelper", 2);
        let _ = AUDIO_PLAY_HELPER_DETOUR.create_logged(
            "AudioSource::PlayHelper",
            audio_play,
            audio_play_helper_detour as *const (),
            false,
        );
        let audio_oneshot =
            resolve_method_code("UnityEngine", "AudioSource", "PlayOneShotHelper", 3);
        let _ = AUDIO_PLAY_ONESHOT_DETOUR.create_logged(
            "AudioSource::PlayOneShotHelper",
            audio_oneshot,
            audio_play_oneshot_detour as *const (),
            false,
        );

        // 6. Shift+Click Delete
        FN_ITEM_UI_GET_INSTANCE.store(
            resolve_method_code("EFT.UI", "ItemUiContext", "get_Instance", 0),
            Ordering::Release,
        );
        let item_click = resolve_method_code("EFT.UI.DragAndDrop", "ItemView", "OnClick", 3);
        let _ = ITEM_VIEW_ON_CLICK_DETOUR.create_logged(
            "ItemView::OnClick",
            item_click,
            item_view_click_detour as *const (),
            false,
        );
        let show_msg_5 = resolve_method_code("EFT.UI", "ItemUiContext", "ShowMessageWindow", 5);
        let _ = SHOW_MESSAGE_WINDOW_5_DETOUR.create_logged(
            "ItemUiContext::ShowMessageWindow(5)",
            show_msg_5,
            show_message_window_5_detour as *const (),
            false,
        );
        let show_msg_9 = resolve_method_code("EFT.UI", "ItemUiContext", "ShowMessageWindow", 9);
        let _ = SHOW_MESSAGE_WINDOW_9_DETOUR.create_logged(
            "ItemUiContext::ShowMessageWindow(9)",
            show_msg_9,
            show_message_window_9_detour as *const (),
            false,
        );

        // 7. Streamer Mode
        let sm_avail = resolve_method_code("EFT", "Profile", "get_IsStreamerModeAvailable", 0);
        let _ = STREAMER_AVAILABLE_DETOUR.create_logged(
            "Profile::get_IsStreamerModeAvailable",
            sm_avail,
            streamer_available_detour as *const (),
            false,
        );
        let sm_local =
            resolve_method_code("", "ProfileDataContainerExtension", "IsLocalStreamer", 1);
        let _ = STREAMER_IS_LOCAL_DETOUR.create_logged(
            "ProfileDataContainerExtension::IsLocalStreamer",
            sm_local,
            streamer_is_local_detour as *const (),
            false,
        );
        let sm_active = resolve_method_code(
            "EFT.Settings.Game",
            "GameSettingsController",
            "get_IsStreamerModeActive",
            0,
        );
        let _ = STREAMER_SETTING_ACTIVE_DETOUR.create_logged(
            "GameSettingsController::get_IsStreamerModeActive",
            sm_active,
            streamer_setting_active_detour as *const (),
            false,
        );
        let sm_nick = resolve_method_code("EFT", "Profile", "get_CorrectedNickname", 0);
        let _ = STREAMER_CORRECTED_NICK_DETOUR.create_logged(
            "Profile::get_CorrectedNickname",
            sm_nick,
            streamer_corrected_nick_detour as *const (),
            false,
        );
        let sm_ext_nick = resolve_method_code(
            "",
            "ProfileDataContainerExtension",
            "GetCorrectedNickname",
            1,
        );
        let _ = STREAMER_EXT_NICK_DETOUR.create_logged(
            "ProfileDataContainerExtension::GetCorrectedNickname",
            sm_ext_nick,
            streamer_ext_nick_detour as *const (),
            false,
        );

        // 8. Combat & Weapon Hooks
        let new_recoil = resolve_method_code(
            "EFT.Animations.NewRecoil",
            "NewRecoilShotEffect",
            "AddRecoilForce",
            1,
        );
        let _ = NEW_RECOIL_DETOUR.create_logged(
            "NewRecoilShotEffect::AddRecoilForce",
            new_recoil,
            new_recoil_detour as *const (),
            false,
        );

        let wpn_malf = resolve_method_code(
            "EFT.InventoryLogic",
            "Weapon",
            "get_AllowMalfunction",
            0,
        );
        let _ = WEAPON_ALLOW_MALFUNCTION_DETOUR.create_logged(
            "Weapon::get_AllowMalfunction",
            wpn_malf,
            weapon_allow_malfunction_detour as *const (),
            false,
        );

        let wpn_overheat =
            resolve_method_code("EFT.InventoryLogic", "Weapon", "get_AllowOverheat", 0);
        let _ = WEAPON_ALLOW_OVERHEAT_DETOUR.create_logged(
            "Weapon::get_AllowOverheat",
            wpn_overheat,
            weapon_allow_overheat_detour as *const (),
            false,
        );

        let wpn_dura = resolve_method_code(
            "EFT.InventoryLogic",
            "Weapon",
            "GetDurabilityLossOnShot",
            4,
        );
        let _ = WEAPON_DURABILITY_LOSS_DETOUR.create_logged(
            "Weapon::GetDurabilityLossOnShot",
            wpn_dura,
            weapon_durability_loss_detour as *const (),
            false,
        );

        let wpn_on_shot = resolve_method_code("EFT.InventoryLogic", "Weapon", "OnShot", 5);
        let _ = WEAPON_ON_SHOT_DETOUR.create_logged(
            "Weapon::OnShot",
            wpn_on_shot,
            weapon_on_shot_detour as *const (),
            false,
        );

        let armor_dura = resolve_method_code(
            "EFT.InventoryLogic",
            "ArmorComponent",
            "ApplyDurabilityDamage",
            2,
        );
        let _ = ARMOR_DURABILITY_DETOUR.create_logged(
            "ArmorComponent::ApplyDurabilityDamage",
            armor_dura,
            armor_durability_detour as *const (),
            false,
        );

        let armor_exp_dura = resolve_method_code(
            "EFT.InventoryLogic",
            "ArmorComponent",
            "ApplyExplosionDurabilityDamage",
            3,
        );
        let _ = ARMOR_EXPLOSION_DURABILITY_DETOUR.create_logged(
            "ArmorComponent::ApplyExplosionDurabilityDamage",
            armor_exp_dura,
            armor_explosion_durability_detour as *const (),
            false,
        );

        let mut init_shot = crate::il2cpp::api::resolve_nested_method_code(
            "EFT",
            "FirearmController",
            "Player",
            "InitiateShot",
            7,
        );
        if init_shot == 0 {
            init_shot = crate::il2cpp::api::resolve_nested_method_code(
                "EFT",
                "FirearmController",
                "Player",
                "InitiateShot",
                -1,
            );
        }
        let _ = FIREARM_INITIATE_SHOT_DETOUR.create_logged(
            "Player.FirearmController::InitiateShot",
            init_shot,
            firearm_initiate_shot_detour as *const (),
            false,
        );
    }
}

pub fn apply_streamer_mode(_enabled: bool) {
    // Hooks dynamically inspect `cfg.player.streamer_mode`
}

unsafe fn is_local_health_controller(hc: usize) -> bool {
    let Some(lp) = world::local_player() else {
        return false;
    };
    if !is_valid_address(hc) {
        return false;
    }
    if crate::game::functions::player_get_active_health_controller(lp) == hc {
        return true;
    }
    read_obj_field::<usize>(hc, "Player").unwrap_or(0) == lp
}

unsafe extern "C" fn change_energy_detour(this_ptr: usize, mut val: f32, method: usize) {
    if val < 0.0
        && config::read(|cfg| cfg.player.no_food_water_drain || cfg.player.godmode)
        && is_local_health_controller(this_ptr)
    {
        val = 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(CHANGE_ENERGY_DETOUR.trampoline_ptr());
    orig(this_ptr, val, method);
}

unsafe extern "C" fn change_hydration_detour(this_ptr: usize, mut val: f32, method: usize) {
    if val < 0.0
        && config::read(|cfg| cfg.player.no_food_water_drain || cfg.player.godmode)
        && is_local_health_controller(this_ptr)
    {
        val = 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(CHANGE_HYDRATION_DETOUR.trampoline_ptr());
    orig(this_ptr, val, method);
}

unsafe extern "C" fn handle_fall_detour(this_ptr: usize, height: f32, method: usize) -> f32 {
    if config::read(|cfg| cfg.player.godmode || cfg.player.fly_mode)
        && is_local_health_controller(this_ptr)
    {
        return 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize) -> f32;
    let orig: FnOrig = std::mem::transmute(HANDLE_FALL_DETOUR.trampoline_ptr());
    orig(this_ptr, height, method)
}

unsafe extern "C" fn barbed_penalty_detour(this_ptr: usize, player: usize, method: usize) {
    if config::read(|cfg| cfg.player.godmode) && world::local_player() == Some(player) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize);
    let orig: FnOrig = std::mem::transmute(BARBED_PENALTY_DETOUR.trampoline_ptr());
    orig(this_ptr, player, method);
}

unsafe extern "C" fn barbed_damage_detour(
    this_ptr: usize,
    player: usize,
    body_part: usize,
    method: usize,
) {
    if config::read(|cfg| cfg.player.godmode) && world::local_player() == Some(player) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize, usize);
    let orig: FnOrig = std::mem::transmute(BARBED_DAMAGE_DETOUR.trampoline_ptr());
    orig(this_ptr, player, body_part, method);
}

unsafe extern "C" fn minefield_damage_detour(
    this_ptr: usize,
    player: usize,
    distance: f32,
    first: bool,
    is_collateral: bool,
    method: usize,
) {
    if config::read(|cfg| cfg.player.godmode) && world::local_player() == Some(player) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, f32, bool, bool, usize);
    let orig: FnOrig = std::mem::transmute(MINEFIELD_DAMAGE_DETOUR.trampoline_ptr());
    orig(this_ptr, player, distance, first, is_collateral, method);
}

unsafe extern "C" fn minefield_explode_detour(
    this_ptr: usize,
    player: usize,
    first: bool,
    method: usize,
) {
    if config::read(|cfg| cfg.player.godmode) && world::local_player() == Some(player) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, bool, usize);
    let orig: FnOrig = std::mem::transmute(MINEFIELD_EXPLODE_DETOUR.trampoline_ptr());
    orig(this_ptr, player, first, method);
}

unsafe extern "C" fn sniper_shoot_detour(
    this_ptr: usize,
    player: usize,
    is_in_trigger_zone: bool,
    first: bool,
    lethal: bool,
    method: usize,
) {
    if config::read(|cfg| cfg.player.godmode) && world::local_player() == Some(player) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, bool, bool, bool, usize);
    let orig: FnOrig = std::mem::transmute(SNIPER_SHOOT_DETOUR.trampoline_ptr());
    orig(this_ptr, player, is_in_trigger_zone, first, lethal, method);
}

unsafe extern "C" fn stamina_consume_detour(
    this_ptr: usize,
    consumption: usize,
    from_damage: bool,
    method: usize,
) -> f32 {
    if config::read(|cfg| cfg.player.inf_stamina) {
        return 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, bool, usize) -> f32;
    let orig: FnOrig = std::mem::transmute(STAMINA_CONSUME_DETOUR.trampoline_ptr());
    orig(this_ptr, consumption, from_damage, method)
}

unsafe extern "C" fn stamina_process_detour(this_ptr: usize, dt: f32, method: usize) {
    if config::read(|cfg| cfg.player.inf_stamina) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(STAMINA_PROCESS_DETOUR.trampoline_ptr());
    orig(this_ptr, dt, method);
}

unsafe extern "C" fn door_breach_detour(this_ptr: usize, pos: Vector3, method: usize) -> bool {
    if config::read(|cfg| cfg.player.breach_any_door) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, Vector3, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(DOOR_BREACH_DETOUR.trampoline_ptr());
    orig(this_ptr, pos, method)
}

unsafe extern "C" fn gym_qte_detour(
    this_ptr: usize,
    mut succeed: bool,
    arg2: usize,
    method: usize,
) {
    if config::read(|cfg| cfg.player.gym_always_succeed) {
        succeed = true;
    }
    type FnOrig = unsafe extern "C" fn(usize, bool, usize, usize);
    let orig: FnOrig = std::mem::transmute(GYM_QTE_DETOUR.trampoline_ptr());
    orig(this_ptr, succeed, arg2, method);
}

unsafe extern "C" fn lucky_search_detour(this_ptr: usize, method: usize) -> f32 {
    if config::read(|cfg| cfg.player.lucky_search) {
        return 1.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> f32;
    let orig: FnOrig = std::mem::transmute(LUCKY_SEARCH_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn search_is_searched_detour(
    this_ptr: usize,
    item: usize,
    method: usize,
) -> bool {
    if world::is_in_game() && config::read(|cfg| cfg.player.instant_search) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(SEARCH_IS_SEARCHED_DETOUR.trampoline_ptr());
    orig(this_ptr, item, method)
}

unsafe extern "C" fn search_unknown_items_detour(
    this_ptr: usize,
    item: usize,
    method: usize,
) -> bool {
    if world::is_in_game() && config::read(|cfg| cfg.player.instant_search) {
        return false;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(SEARCH_UNKNOWN_ITEMS_DETOUR.trampoline_ptr());
    orig(this_ptr, item, method)
}

unsafe extern "C" fn active_search_known_detour(
    this_ptr: usize,
    item: usize,
    address: usize,
    method: usize,
) -> bool {
    if world::is_in_game() && config::read(|cfg| cfg.player.instant_search) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(ACTIVE_SEARCH_KNOWN_DETOUR.trampoline_ptr());
    orig(this_ptr, item, address, method)
}

unsafe extern "C" fn bot_spotted_detour(
    this_ptr: usize,
    player: usize,
    main_player: usize,
    reason: usize,
    method: usize,
) {
    if config::read(|cfg| cfg.player.ai_ignore) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize, usize, usize);
    let orig: FnOrig = std::mem::transmute(BOT_SPOTTED_DETOUR.trampoline_ptr());
    orig(this_ptr, player, main_player, reason, method);
}

unsafe extern "C" fn bot_last_see_detour(this_ptr: usize, method: usize) {
    if config::read(|cfg| cfg.player.ai_ignore) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(BOT_LAST_SEE_DETOUR.trampoline_ptr());
    orig(this_ptr, method);
}

unsafe extern "C" fn bot_set_goal_enemy_detour(
    this_ptr: usize,
    enemy_info: usize,
    method: usize,
) {
    if config::read(|cfg| cfg.player.ai_ignore) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize, usize);
    let orig: FnOrig = std::mem::transmute(BOT_SET_GOAL_ENEMY_DETOUR.trampoline_ptr());
    orig(this_ptr, enemy_info, method);
}

unsafe extern "C" fn cam_late_update_detour(this_ptr: usize, method: usize) {
    type FnOrig = unsafe extern "C" fn(usize, usize);
    let orig: FnOrig = std::mem::transmute(CAM_LATE_UPDATE_DETOUR.trampoline_ptr());
    orig(this_ptr, method);

    third_person::update_from_late_update(this_ptr);
}

unsafe fn apply_slomo_pitch_to_source(audio_source: usize) {
    if !world::is_in_game() {
        return;
    }
    let (slomo, pitch_audio, scale) = config::read(|cfg| {
        (
            cfg.player.slomo,
            cfg.player.slomo_pitch_audio,
            cfg.player.slomo_scale.clamp(0.05, 1.0),
        )
    });
    if slomo && pitch_audio && is_unity_object_alive(audio_source) {
        let mut cur_pitch = 1.0f32;
        let get_pitch_addr = FN_AUDIO_GET_PITCH.load(Ordering::Relaxed);
        if get_pitch_addr != 0 {
            type FnGetPitch = unsafe extern "C" fn(usize, usize) -> f32;
            let f_get: FnGetPitch = std::mem::transmute(get_pitch_addr);
            cur_pitch = f_get(audio_source, 0);
        }
        if cur_pitch > scale * 1.25 {
            type FnPitch = unsafe extern "C" fn(usize, f32, usize);
            let orig_pitch: FnPitch = std::mem::transmute(AUDIO_SET_PITCH_DETOUR.trampoline_ptr());
            orig_pitch(audio_source, cur_pitch * scale, 0);
        }
    }
}

unsafe extern "C" fn audio_set_pitch_detour(this_ptr: usize, mut pitch: f32, method: usize) {
    if world::is_in_game() {
        let (slomo, pitch_audio, scale) = config::read(|cfg| {
            (
                cfg.player.slomo,
                cfg.player.slomo_pitch_audio,
                cfg.player.slomo_scale.clamp(0.05, 1.0),
            )
        });
        if slomo && pitch_audio {
            pitch *= scale;
        }
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(AUDIO_SET_PITCH_DETOUR.trampoline_ptr());
    orig(this_ptr, pitch, method);
}

unsafe extern "C" fn audio_play_helper_detour(source: usize, delay: u64, method: usize) {
    apply_slomo_pitch_to_source(source);
    type FnOrig = unsafe extern "C" fn(usize, u64, usize);
    let orig: FnOrig = std::mem::transmute(AUDIO_PLAY_HELPER_DETOUR.trampoline_ptr());
    orig(source, delay, method);
}

unsafe extern "C" fn audio_play_oneshot_detour(
    source: usize,
    clip: usize,
    volume_scale: f32,
    method: usize,
) {
    apply_slomo_pitch_to_source(source);
    type FnOrig = unsafe extern "C" fn(usize, usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(AUDIO_PLAY_ONESHOT_DETOUR.trampoline_ptr());
    orig(source, clip, volume_scale, method);
}

unsafe extern "C" fn item_view_click_detour(
    this_ptr: usize,
    button: i32,
    position: Vector2,
    double_click: bool,
    method: usize,
) {
    let shift_del = config::read(|cfg| cfg.player.shift_click_delete);
    // button == 0 is PointerEventData.InputButton.Left
    if shift_del && button == 0 && is_valid_address(this_ptr) {
        let shift_down = (GetAsyncKeyState(VK_LSHIFT.0 as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;

        if shift_down {
            let klass = *(this_ptr as *const *mut Il2CppClass);
            let cname = class_get_name(klass).unwrap_or("");
            let is_restricted = cname.contains("Trading")
                || cname.contains("Ragfair")
                || cname.contains("Insurance")
                || cname.contains("AssembleBuild");

            if !is_restricted {
                if let Some(item) =
                    read_obj_field_any::<usize>(this_ptr, &["<Item>k__BackingField", "_item"])
                {
                    let get_inst = FN_ITEM_UI_GET_INSTANCE.load(Ordering::Relaxed);
                    if is_valid_address(item) && get_inst != 0 {
                        type FnGetInst = unsafe extern "C" fn(usize) -> usize;
                        let inst = (std::mem::transmute::<usize, FnGetInst>(get_inst))(0);
                        if is_valid_address(inst) {
                            let mut throw_mi =
                                MI_ITEM_UI_THROW_ITEM.load(Ordering::Relaxed) as *const MethodInfo;
                            if throw_mi.is_null() {
                                let ui_klass = *(inst as *const *mut Il2CppClass);
                                throw_mi = find_method_in_class(ui_klass, "ThrowItem", 1);
                                if throw_mi.is_null() {
                                    throw_mi = find_method_in_class(ui_klass, "ThrowItem", 2);
                                }
                                if !throw_mi.is_null() {
                                    MI_ITEM_UI_THROW_ITEM
                                        .store(throw_mi as usize, Ordering::Release);
                                }
                            }
                            if !throw_mi.is_null() {
                                let mut args: [*mut c_void; 2] =
                                    [item as *mut c_void, std::ptr::null_mut()];
                                state::FORCE_AUTO_ACCEPT_DELETE.store(true, Ordering::SeqCst);
                                let _ = invoke(throw_mi, inst as *mut c_void, args.as_mut_ptr());
                                state::FORCE_AUTO_ACCEPT_DELETE.store(false, Ordering::SeqCst);
                                return;
                            }
                        }
                    }
                }
            }
        }
    }

    type FnOrig = unsafe extern "C" fn(usize, i32, Vector2, bool, usize);
    let orig: FnOrig = std::mem::transmute(ITEM_VIEW_ON_CLICK_DETOUR.trampoline_ptr());
    orig(this_ptr, button, position, double_click, method);
}

unsafe fn invoke_action_delegate(accept_action: usize) {
    if !is_valid_address(accept_action) {
        return;
    }
    let mut invoke_addr = FN_ACTION_INVOKE.load(Ordering::Relaxed);
    if invoke_addr == 0 {
        let k = *(accept_action as *const *mut Il2CppClass);
        invoke_addr = get_method_code_from_class(k, "Invoke", 0);
        if invoke_addr != 0 {
            FN_ACTION_INVOKE.store(invoke_addr, Ordering::Release);
        }
    }
    if invoke_addr != 0 {
        type FnInvoke = unsafe extern "C" fn(usize, usize);
        let f: FnInvoke = std::mem::transmute(invoke_addr);
        f(accept_action, 0);
    }
}

unsafe fn accept_dialog_context(ctx_obj: usize) {
    if !is_valid_address(ctx_obj) {
        return;
    }
    let ctx_klass = *(ctx_obj as *const *mut Il2CppClass);
    if ctx_klass.is_null() {
        return;
    }
    let mut accept_mi = find_method_in_class(ctx_klass, "AcceptAndClose", 0);
    if accept_mi.is_null() {
        accept_mi = find_method_in_class(ctx_klass, "Accept", 0);
    }
    if !accept_mi.is_null() {
        let _ = invoke(accept_mi, ctx_obj as *mut c_void, std::ptr::null_mut());
    }
}

unsafe extern "C" fn show_message_window_5_detour(
    this_ptr: usize,
    out_window_context: *mut usize,
    description: usize,
    caption: usize,
    force_show: bool,
    exit_acts_as_accept: bool,
    method: usize,
) -> usize {
    let should_auto_accept = state::FORCE_AUTO_ACCEPT_DELETE.swap(false, Ordering::SeqCst);

    type FnOrig =
        unsafe extern "C" fn(usize, *mut usize, usize, usize, bool, bool, usize) -> usize;
    let orig: FnOrig = std::mem::transmute(SHOW_MESSAGE_WINDOW_5_DETOUR.trampoline_ptr());
    let ret = orig(
        this_ptr,
        out_window_context,
        description,
        caption,
        force_show,
        exit_acts_as_accept,
        method,
    );

    if should_auto_accept && !out_window_context.is_null() {
        accept_dialog_context(*out_window_context);
    }

    ret
}

unsafe extern "C" fn show_message_window_9_detour(
    this_ptr: usize,
    description: usize,
    accept_action: usize,
    cancel_action: usize,
    caption: usize,
    time: f32,
    force_show: bool,
    alignment: i32,
    show_cursor: bool,
    exit_acts_as_accept: bool,
    method: usize,
) -> usize {
    let should_auto_accept = state::FORCE_AUTO_ACCEPT_DELETE.swap(false, Ordering::SeqCst);

    type FnOrig = unsafe extern "C" fn(
        usize,
        usize,
        usize,
        usize,
        usize,
        f32,
        bool,
        i32,
        bool,
        bool,
        usize,
    ) -> usize;
    let orig: FnOrig = std::mem::transmute(SHOW_MESSAGE_WINDOW_9_DETOUR.trampoline_ptr());
    let ret = orig(
        this_ptr,
        description,
        accept_action,
        cancel_action,
        caption,
        time,
        force_show,
        alignment,
        show_cursor,
        exit_acts_as_accept,
        method,
    );

    if should_auto_accept {
        invoke_action_delegate(accept_action);
        accept_dialog_context(ret);
    }

    ret
}

unsafe fn streamer_tag_string() -> *mut Il2CppString {
    string_new("<Streamer>")
}

unsafe extern "C" fn streamer_available_detour(this_ptr: usize, method: usize) -> bool {
    if config::read(|cfg| cfg.player.streamer_mode) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(STREAMER_AVAILABLE_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn streamer_is_local_detour(profile: usize, method: usize) -> bool {
    if config::read(|cfg| cfg.player.streamer_mode) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(STREAMER_IS_LOCAL_DETOUR.trampoline_ptr());
    orig(profile, method)
}

unsafe extern "C" fn streamer_setting_active_detour(this_ptr: usize, method: usize) -> bool {
    if config::read(|cfg| cfg.player.streamer_mode) {
        return true;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(STREAMER_SETTING_ACTIVE_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn streamer_corrected_nick_detour(
    this_ptr: usize,
    method: usize,
) -> *mut Il2CppString {
    if config::read(|cfg| cfg.player.streamer_mode) {
        let s = streamer_tag_string();
        if !s.is_null() {
            return s;
        }
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> *mut Il2CppString;
    let orig: FnOrig = std::mem::transmute(STREAMER_CORRECTED_NICK_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn streamer_ext_nick_detour(
    profile_data: usize,
    method: usize,
) -> *mut Il2CppString {
    if config::read(|cfg| cfg.player.streamer_mode) {
        let s = streamer_tag_string();
        if !s.is_null() {
            return s;
        }
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> *mut Il2CppString;
    let orig: FnOrig = std::mem::transmute(STREAMER_EXT_NICK_DETOUR.trampoline_ptr());
    orig(profile_data, method)
}

unsafe extern "C" fn new_recoil_detour(this_ptr: usize, incoming_force: f32, method: usize) {
    if config::read(|cfg| cfg.combat.no_recoil) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(NEW_RECOIL_DETOUR.trampoline_ptr());
    orig(this_ptr, incoming_force, method);
}

unsafe extern "C" fn weapon_allow_malfunction_detour(this_ptr: usize, method: usize) -> bool {
    if config::read(|cfg| cfg.combat.no_weapon_malfunction) {
        return false;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(WEAPON_ALLOW_MALFUNCTION_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn weapon_allow_overheat_detour(this_ptr: usize, method: usize) -> bool {
    if config::read(|cfg| cfg.combat.no_weapon_overheat) {
        return false;
    }
    type FnOrig = unsafe extern "C" fn(usize, usize) -> bool;
    let orig: FnOrig = std::mem::transmute(WEAPON_ALLOW_OVERHEAT_DETOUR.trampoline_ptr());
    orig(this_ptr, method)
}

unsafe extern "C" fn weapon_durability_loss_detour(
    this_ptr: usize,
    ammo_burn_ratio: f32,
    overheat_factor: f32,
    skill_weapon_treatment_factor: f32,
    mods_burn_ratio: *mut f32,
    method: usize,
) -> f32 {
    if config::read(|cfg| cfg.combat.no_weapon_durability_loss) {
        return 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, f32, f32, *mut f32, usize) -> f32;
    let orig: FnOrig = std::mem::transmute(WEAPON_DURABILITY_LOSS_DETOUR.trampoline_ptr());
    orig(
        this_ptr,
        ammo_burn_ratio,
        overheat_factor,
        skill_weapon_treatment_factor,
        mods_burn_ratio,
        method,
    )
}

unsafe extern "C" fn weapon_on_shot_detour(
    this_ptr: usize,
    ammo_burn_ratio: f32,
    ammo_heat_factor: f32,
    skill_weapon_treatment_factor: f32,
    overheat_settings: usize,
    past_time: f32,
    method: usize,
) {
    type FnOrig = unsafe extern "C" fn(usize, f32, f32, f32, usize, f32, usize);
    let orig: FnOrig = std::mem::transmute(WEAPON_ON_SHOT_DETOUR.trampoline_ptr());
    orig(
        this_ptr,
        ammo_burn_ratio,
        ammo_heat_factor,
        skill_weapon_treatment_factor,
        overheat_settings,
        past_time,
        method,
    );

    if !config::read(|cfg| cfg.combat.inf_ammo) || !is_valid_address(this_ptr) {
        return;
    }

    if let Some(mag_slot) = read_obj_field::<usize>(this_ptr, "_magSlotCache") {
        if is_valid_address(mag_slot) {
            if let Some(mag_item) =
                read_obj_field::<usize>(mag_slot, "<ContainedItem>k__BackingField")
            {
                if is_valid_address(mag_item)
                    && read_obj_field::<usize>(mag_item, "<Cartridges>k__BackingField").unwrap_or(0)
                        != 0
                {
                    let ammo_item = crate::game::functions::magazine_first_real_ammo(mag_item);
                    if is_valid_address(ammo_item) {
                        if let Some(count) = read_obj_field::<i32>(ammo_item, "StackObjectsCount") {
                            let _ = crate::il2cpp::api::write_obj_field::<i32>(
                                ammo_item,
                                "StackObjectsCount",
                                count.saturating_add(1),
                            );
                        }
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn armor_durability_detour(
    this_ptr: usize,
    armor_damage: f32,
    armor_components: usize,
    method: usize,
) {
    if config::read(|cfg| cfg.combat.no_armor_durability_loss) {
        return;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize, usize);
    let orig: FnOrig = std::mem::transmute(ARMOR_DURABILITY_DETOUR.trampoline_ptr());
    orig(this_ptr, armor_damage, armor_components, method);
}

unsafe extern "C" fn armor_explosion_durability_detour(
    this_ptr: usize,
    armor_damage: f32,
    damage_info: usize,
    armor_components: usize,
    method: usize,
) -> f32 {
    if config::read(|cfg| cfg.combat.no_armor_durability_loss) {
        return 0.0;
    }
    type FnOrig = unsafe extern "C" fn(usize, f32, usize, usize, usize) -> f32;
    let orig: FnOrig = std::mem::transmute(ARMOR_EXPLOSION_DURABILITY_DETOUR.trampoline_ptr());
    orig(this_ptr, armor_damage, damage_info, armor_components, method)
}

unsafe extern "C" fn firearm_initiate_shot_detour(
    this_ptr: usize,
    weapon: usize,
    ammo: usize,
    mut shot_position: Vector3,
    mut shot_direction: Vector3,
    mut fireport_position: Vector3,
    chamber_index: i32,
    overheat: f32,
    method: usize,
) {
    let (magic_bullet, hit_chance) =
        config::read(|cfg| (cfg.combat.magic_bullet, cfg.combat.aimbot_hit_chance));

    if magic_bullet && is_valid_address(this_ptr) {
        if let Some(target_pos) = crate::features::combat::active_magic_bullet_target() {
            if crate::features::combat::roll_hit_chance(hit_chance) {
                if let Some(local_player) = world::local_player() {
                    let owner = read_obj_field::<usize>(this_ptr, "_player").unwrap_or(0);
                    if owner == local_player {
                        shot_position = target_pos;
                        shot_direction = Vector3::new(0.0, -1.0, 0.0);
                        fireport_position = target_pos;
                    }
                }
            }
        }
    }

    type FnOrig =
        unsafe extern "C" fn(usize, usize, usize, Vector3, Vector3, Vector3, i32, f32, usize);
    let orig: FnOrig = std::mem::transmute(FIREARM_INITIATE_SHOT_DETOUR.trampoline_ptr());
    orig(
        this_ptr,
        weapon,
        ammo,
        shot_position,
        shot_direction,
        fireport_position,
        chamber_index,
        overheat,
        method,
    );
}


