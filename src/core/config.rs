use crate::core::logger::config_dir;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    // Core Offline & Startup
    pub offline_raid_patch: bool,
    pub skip_profile_select: bool,

    // Health & Survival
    pub godmode: bool,
    pub inf_stamina: bool,
    pub no_food_water_drain: bool,

    // Movement & Physics
    pub speed_hack: bool,
    pub sprint_multiplier: f32,
    pub acceleration_multiplier: f32,
    pub no_inertia: bool,
    pub fly_mode: bool,
    pub fly_speed: f32,
    pub phase_mode: bool,
    pub phase_speed: f32,

    // Camera
    pub third_person: bool,
    pub third_person_distance: f32,
    pub third_person_shoulder: f32,
    pub third_person_height: f32,
    pub third_person_pitch: f32,
    pub third_person_yaw: f32,
    pub third_person_collision: bool,
    pub third_person_crosshair: bool,
    pub third_person_crosshair_color: [f32; 4],
    pub third_person_crosshair_offset_x: f32,
    pub third_person_crosshair_offset_y: f32,

    // Time & Gravity
    pub slomo: bool,
    pub slomo_scale: f32,
    pub slomo_pitch_audio: bool,

    pub gravity_editor: bool,
    pub gravity_y: f32,
    pub gravity_affect_physics: bool,
    pub gravity_affect_player: bool,

    // World & Utility Toggles
    pub ai_ignore: bool,
    pub instant_search: bool,
    pub lucky_search: bool,
    pub breach_any_door: bool,
    pub gym_always_succeed: bool,
    pub shift_click_delete: bool,
    pub streamer_mode: bool,

    // Action Scopes
    pub mass_kill_scope: usize,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            offline_raid_patch: true,
            skip_profile_select: true,

            godmode: false,
            inf_stamina: false,
            no_food_water_drain: false,

            speed_hack: false,
            sprint_multiplier: 1.5,
            acceleration_multiplier: 1.5,
            no_inertia: true,
            fly_mode: false,
            fly_speed: 5.0,
            phase_mode: false,
            phase_speed: 5.0,

            third_person: false,
            third_person_distance: 2.0,
            third_person_shoulder: 0.45,
            third_person_height: 0.15,
            third_person_pitch: 0.0,
            third_person_yaw: 0.0,
            third_person_collision: true,
            third_person_crosshair: true,
            third_person_crosshair_color: [0.55, 1.0, 0.23, 0.95],
            third_person_crosshair_offset_x: 0.0,
            third_person_crosshair_offset_y: 0.0,

            slomo: false,
            slomo_scale: 0.25,
            slomo_pitch_audio: true,

            gravity_editor: false,
            gravity_y: -9.81,
            gravity_affect_physics: true,
            gravity_affect_player: true,

            ai_ignore: false,
            instant_search: true,
            lucky_search: false,
            breach_any_door: false,
            gym_always_succeed: false,
            shift_click_delete: false,
            streamer_mode: false,

            mass_kill_scope: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CombatConfig {
    // Weapon Handling
    pub no_recoil: bool,
    pub no_sway: bool,
    pub instant_ads: bool,

    // Ammo & Durability
    pub inf_ammo: bool,
    pub no_weapon_malfunction: bool,
    pub no_weapon_overheat: bool,
    pub no_weapon_durability_loss: bool,
    pub no_armor_durability_loss: bool,

    // Magic Bullet Aimbot
    pub magic_bullet: bool,
    pub aimbot_bone: usize,
    pub aimbot_max_distance: f32,
    pub aimbot_fov: f32,
    pub aimbot_draw_fov: bool,
    pub aimbot_hit_chance: f32,
    pub aimbot_show_target: bool,
    pub aimbot_target_size: f32,
    pub aimbot_target_color: [f32; 4],
}

impl Default for CombatConfig {
    fn default() -> Self {
        Self {
            no_recoil: false,
            no_sway: false,
            instant_ads: false,

            inf_ammo: false,
            no_weapon_malfunction: false,
            no_weapon_overheat: false,
            no_weapon_durability_loss: false,
            no_armor_durability_loss: false,

            magic_bullet: false,
            aimbot_bone: 0, // Head
            aimbot_max_distance: 300.0,
            aimbot_fov: 180.0,
            aimbot_draw_fov: true,
            aimbot_hit_chance: 100.0,
            aimbot_show_target: true,
            aimbot_target_size: 4.5,
            aimbot_target_color: [0.55, 1.0, 0.23, 0.95],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VisualsConfig {
    pub esp_disable_in_inventory: bool,
    pub esp_font_scale: f32,

    // Player & AI ESP
    pub esp_players: bool,
    pub esp_players_names: bool,
    pub esp_players_bones: bool,
    pub esp_players_boxes: bool,
    pub esp_players_max_dist: f32,
    pub esp_players_pmcs: bool,
    pub esp_players_scavs: bool,
    pub esp_players_sniper_scavs: bool,
    pub esp_players_raiders: bool,
    pub esp_players_rogues: bool,
    pub esp_players_cultists: bool,
    pub esp_players_bosses: bool,
    pub esp_players_boss_guards: bool,
    pub esp_players_other: bool,

    pub esp_color_pmcs: [f32; 4],
    pub esp_color_scavs: [f32; 4],
    pub esp_color_sniper_scavs: [f32; 4],
    pub esp_color_raiders: [f32; 4],
    pub esp_color_rogues: [f32; 4],
    pub esp_color_cultists: [f32; 4],
    pub esp_color_bosses: [f32; 4],
    pub esp_color_boss_guards: [f32; 4],
    pub esp_color_other: [f32; 4],

    // World & Loot ESP
    pub esp_items: bool,
    pub esp_items_max_dist: f32,
    pub esp_item_filter: String,
    pub esp_color_items: [f32; 4],

    pub esp_containers: bool,
    pub esp_containers_names: bool,
    pub esp_containers_contents: bool,
    pub esp_containers_max_dist: f32,
    pub esp_color_containers: [f32; 4],

    pub esp_corpses: bool,
    pub esp_corpses_max_dist: f32,
    pub esp_color_corpses: [f32; 4],

    pub esp_quest: bool,
    pub esp_exfils: bool,
    pub esp_transits: bool,

    // Vision & Camera Effects
    pub night_vision: bool,
    pub thermal_vision: bool,
    pub no_visor: bool,
}

impl Default for VisualsConfig {
    fn default() -> Self {
        Self {
            esp_disable_in_inventory: true,
            esp_font_scale: 1.0,

            esp_players: false,
            esp_players_names: true,
            esp_players_bones: true,
            esp_players_boxes: false,
            esp_players_max_dist: 800.0,
            esp_players_pmcs: true,
            esp_players_scavs: true,
            esp_players_sniper_scavs: true,
            esp_players_raiders: true,
            esp_players_rogues: true,
            esp_players_cultists: true,
            esp_players_bosses: true,
            esp_players_boss_guards: true,
            esp_players_other: true,

            esp_color_pmcs: [0.35, 0.95, 1.0, 1.0],
            esp_color_scavs: [0.55, 1.0, 0.30, 1.0],
            esp_color_sniper_scavs: [1.0, 0.85, 0.25, 1.0],
            esp_color_raiders: [1.0, 0.55, 0.20, 1.0],
            esp_color_rogues: [1.0, 0.45, 0.35, 1.0],
            esp_color_cultists: [0.75, 0.40, 1.0, 1.0],
            esp_color_bosses: [1.0, 0.22, 0.32, 1.0],
            esp_color_boss_guards: [1.0, 0.45, 0.55, 1.0],
            esp_color_other: [0.85, 0.90, 0.85, 1.0],

            esp_items: false,
            esp_items_max_dist: 250.0,
            esp_item_filter: String::new(),
            esp_color_items: [0.55, 1.0, 0.65, 1.0],

            esp_containers: false,
            esp_containers_names: true,
            esp_containers_contents: false,
            esp_containers_max_dist: 150.0,
            esp_color_containers: [1.0, 0.82, 0.35, 1.0],

            esp_corpses: false,
            esp_corpses_max_dist: 250.0,
            esp_color_corpses: [0.75, 0.78, 0.82, 0.95],

            esp_quest: false,
            esp_exfils: false,
            esp_transits: true,

            night_vision: false,
            thermal_vision: false,
            no_visor: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub menu_toggle_vk: u32,
    pub show_watermark: bool,
    /// Strain theme ID matching DankLoader: "og", "haze", "dream", "diesel", "lights"
    pub strain_theme: String,
    pub player: PlayerConfig,
    pub combat: CombatConfig,
    pub visuals: VisualsConfig,
    pub feature_hotkeys: HashMap<String, u32>,
    pub favorites: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            menu_toggle_vk: 0x71, // VK_F2
            show_watermark: true,
            strain_theme: "og".to_string(),
            player: PlayerConfig::default(),
            combat: CombatConfig::default(),
            visuals: VisualsConfig::default(),
            feature_hotkeys: HashMap::new(),
            favorites: Vec::new(),
        }
    }
}

static CONFIG: Lazy<RwLock<AppConfig>> = Lazy::new(|| RwLock::new(AppConfig::default()));

fn config_file_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn init() {
    let path = config_file_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<AppConfig>(&text) {
                // Offline raid patch is permanently active for safety
                parsed.player.offline_raid_patch = true;
                *CONFIG.write() = parsed;
                crate::info!("Loaded configuration from {:?}", path);
                return;
            }
        }
    }
    save();
}

pub fn save() {
    let path = config_file_path();
    let cfg = CONFIG.read().clone();
    if let Ok(json) = serde_json::to_string_pretty(&cfg) {
        let _ = fs::write(path, json);
    }
}

pub fn read<R>(f: impl FnOnce(&AppConfig) -> R) -> R {
    let guard = CONFIG.read();
    f(&guard)
}

pub fn write<R>(f: impl FnOnce(&mut AppConfig) -> R) -> R {
    let res = {
        let mut guard = CONFIG.write();
        let r = f(&mut guard);
        guard.player.offline_raid_patch = true;
        r
    };
    save();
    res
}

pub fn snapshot() -> AppConfig {
    CONFIG.read().clone()
}
