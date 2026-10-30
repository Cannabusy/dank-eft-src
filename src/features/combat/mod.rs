use crate::core::config::{self, AppConfig};
use crate::features::{Feature, FeatureGroup, FeatureTab};
use crate::game::{functions, world};
use crate::il2cpp::api::{read_obj_field, write_obj_field};
use crate::il2cpp::types::Vector3;
use crate::memory::ptr::is_valid_address;
use egui::{Color32, Pos2, Stroke};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const BONE_LABELS: &[&str] = &[
    "Head",
    "Neck",
    "Upper Chest (Spine 3)",
    "Center Mass (Spine 2)",
    "Lower Spine (Spine 1)",
    "Pelvis",
];

static AIMBOT_HAS_TARGET: AtomicBool = AtomicBool::new(false);
static AIMBOT_TARGET_X: AtomicU32 = AtomicU32::new(0);
static AIMBOT_TARGET_Y: AtomicU32 = AtomicU32::new(0);
static AIMBOT_TARGET_Z: AtomicU32 = AtomicU32::new(0);
static AIMBOT_RNG_STATE: AtomicU32 = AtomicU32::new(0xA341_316C);

pub fn register_all(reg: &mut crate::features::FeatureRegistry) {
    // Weapon Handling
    reg.register(Box::new(NoRecoilFeature));
    reg.register(Box::new(NoSwayFeature::default()));
    reg.register(Box::new(InstantAdsFeature::default()));

    // Ammo & Durability
    reg.register(Box::new(InfiniteAmmoFeature));
    reg.register(Box::new(NoMalfunctionFeature));
    reg.register(Box::new(NoOverheatFeature));
    reg.register(Box::new(NoWeaponDurabilityFeature));
    reg.register(Box::new(NoArmorDurabilityFeature));

    // Target Acquisition
    reg.register(Box::new(MagicBulletFeature));
}

pub fn active_magic_bullet_target() -> Option<Vector3> {
    if !AIMBOT_HAS_TARGET.load(Ordering::Acquire) {
        return None;
    }
    let x = f32::from_bits(AIMBOT_TARGET_X.load(Ordering::Relaxed));
    let y = f32::from_bits(AIMBOT_TARGET_Y.load(Ordering::Relaxed));
    let z = f32::from_bits(AIMBOT_TARGET_Z.load(Ordering::Relaxed));
    if x == 0.0 && y == 0.0 && z == 0.0 {
        return None;
    }
    Some(Vector3::new(x, y, z))
}

pub fn roll_hit_chance(hit_chance: f32) -> bool {
    if hit_chance >= 99.99 {
        return true;
    }
    if hit_chance <= 0.0 {
        return false;
    }
    let mut x = AIMBOT_RNG_STATE.load(Ordering::Relaxed);
    if x == 0 {
        x = 0xA341_316C;
    }
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    AIMBOT_RNG_STATE.store(x, Ordering::Relaxed);
    let pct = (x % 10_001) as f32 / 100.0;
    pct <= hit_chance
}

pub struct NoRecoilFeature;

impl Feature for NoRecoilFeature {
    fn id(&self) -> &'static str {
        "combat.no_recoil"
    }
    fn name(&self) -> &'static str {
        "No Recoil"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatWeapons
    }
    fn description(&self) -> &'static str {
        "Eliminates vertical and horizontal weapon recoil and muzzle climb."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_recoil
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_recoil = enabled;
    }
}

#[derive(Default)]
pub struct NoSwayFeature {
    was_active: bool,
    cached_breath_intensity: f32,
}

impl Feature for NoSwayFeature {
    fn id(&self) -> &'static str {
        "combat.no_sway"
    }
    fn name(&self) -> &'static str {
        "No Weapon Sway & Breath"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatWeapons
    }
    fn description(&self) -> &'static str {
        "Stabilizes optics by removing breathing sway and motion bob while aiming."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_sway
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_sway = enabled;
    }
    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(pwa) =
                read_obj_field::<usize>(local_player, "<ProceduralWeaponAnimation>k__BackingField")
            else {
                return;
            };
            if !is_valid_address(pwa) {
                return;
            }
            let Some(breath) = read_obj_field::<usize>(pwa, "Breath") else {
                return;
            };
            if !is_valid_address(breath) {
                return;
            }

            if cfg.combat.no_sway {
                if !self.was_active {
                    let cur = read_obj_field::<f32>(breath, "Intensity").unwrap_or(1.0);
                    self.cached_breath_intensity = if cur > 0.05 { cur } else { 1.0 };
                    self.was_active = true;
                }
                let _ = write_obj_field::<f32>(breath, "Intensity", 0.0);
            } else if self.was_active {
                let restore = if self.cached_breath_intensity > 0.05 {
                    self.cached_breath_intensity
                } else {
                    1.0
                };
                let _ = write_obj_field::<f32>(breath, "Intensity", restore);
                self.was_active = false;
            }
        }
    }
    fn on_raid_exit(&mut self) {
        self.was_active = false;
    }
}

#[derive(Default)]
pub struct InstantAdsFeature {
    was_active: bool,
    cached_aim_speed: f32,
}

impl Feature for InstantAdsFeature {
    fn id(&self) -> &'static str {
        "combat.instant_ads"
    }
    fn name(&self) -> &'static str {
        "Instant ADS"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatWeapons
    }
    fn description(&self) -> &'static str {
        "Snaps sights and scopes into position immediately regardless of weapon ergonomics."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.instant_ads
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.instant_ads = enabled;
    }
    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(pwa) =
                read_obj_field::<usize>(local_player, "<ProceduralWeaponAnimation>k__BackingField")
            else {
                return;
            };
            if !is_valid_address(pwa) {
                return;
            }

            if cfg.combat.instant_ads {
                if !self.was_active {
                    let cur = read_obj_field::<f32>(pwa, "AimingSpeed").unwrap_or(1.0);
                    self.cached_aim_speed = if (0.1..50.0).contains(&cur) { cur } else { 1.0 };
                    self.was_active = true;
                }
                let _ = write_obj_field::<f32>(pwa, "AimingSpeed", 100.0);
            } else if self.was_active {
                let restore = if self.cached_aim_speed > 0.1 {
                    self.cached_aim_speed
                } else {
                    1.0
                };
                let _ = write_obj_field::<f32>(pwa, "AimingSpeed", restore);
                self.was_active = false;
            }
        }
    }
    fn on_raid_exit(&mut self) {
        self.was_active = false;
    }
}

pub struct InfiniteAmmoFeature;

impl Feature for InfiniteAmmoFeature {
    fn id(&self) -> &'static str {
        "combat.inf_ammo"
    }
    fn name(&self) -> &'static str {
        "Infinite Ammo"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAmmo
    }
    fn description(&self) -> &'static str {
        "Replenishes ammunition in the active magazine on every shot fired."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.inf_ammo
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.inf_ammo = enabled;
    }
}

pub struct NoMalfunctionFeature;

impl Feature for NoMalfunctionFeature {
    fn id(&self) -> &'static str {
        "combat.no_malfunction"
    }
    fn name(&self) -> &'static str {
        "No Weapon Malfunctions"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAmmo
    }
    fn description(&self) -> &'static str {
        "Prevents weapon jams, misfires, bolt-catch failures, and feed malfunctions."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_weapon_malfunction
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_weapon_malfunction = enabled;
    }
}

pub struct NoOverheatFeature;

impl Feature for NoOverheatFeature {
    fn id(&self) -> &'static str {
        "combat.no_overheat"
    }
    fn name(&self) -> &'static str {
        "No Barrel Overheat"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAmmo
    }
    fn description(&self) -> &'static str {
        "Prevents weapon barrels and suppressors from accumulating heat during sustained fire."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_weapon_overheat
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_weapon_overheat = enabled;
    }
}

pub struct NoWeaponDurabilityFeature;

impl Feature for NoWeaponDurabilityFeature {
    fn id(&self) -> &'static str {
        "combat.no_weapon_durability"
    }
    fn name(&self) -> &'static str {
        "No Weapon Durability Loss"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAmmo
    }
    fn description(&self) -> &'static str {
        "Eliminates weapon receiver and attachment durability burn per shot."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_weapon_durability_loss
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_weapon_durability_loss = enabled;
    }
}

pub struct NoArmorDurabilityFeature;

impl Feature for NoArmorDurabilityFeature {
    fn id(&self) -> &'static str {
        "combat.no_armor_durability"
    }
    fn name(&self) -> &'static str {
        "No Armor Durability Loss"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAmmo
    }
    fn description(&self) -> &'static str {
        "Prevents ballistic and explosive durability damage to armor plates, vests, and helmets."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.no_armor_durability_loss
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.no_armor_durability_loss = enabled;
    }
}

pub struct MagicBulletFeature;

impl Feature for MagicBulletFeature {
    fn id(&self) -> &'static str {
        "combat.magic_bullet"
    }
    fn name(&self) -> &'static str {
        "Magic Bullet Aimbot"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Combat
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CombatAimbot
    }
    fn description(&self) -> &'static str {
        "Redirects fired trajectories directly to the closest target bone inside your FOV circle."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.combat.magic_bullet
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.combat.magic_bullet = enabled;
        if !enabled {
            AIMBOT_HAS_TARGET.store(false, Ordering::Release);
        }
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Target Bone:");
            let idx = cfg.combat.aimbot_bone.min(BONE_LABELS.len() - 1);
            egui::ComboBox::from_id_salt("aimbot_bone_combo")
                .selected_text(BONE_LABELS[idx])
                .show_ui(ui, |ui| {
                    for (i, label) in BONE_LABELS.iter().enumerate() {
                        if ui
                            .selectable_value(&mut cfg.combat.aimbot_bone, i, *label)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label("FOV Radius:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.combat.aimbot_fov, 15.0..=600.0)
                        .suffix(" px")
                        .step_by(5.0),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Max Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.combat.aimbot_max_distance, 25.0..=1000.0)
                        .suffix(" m")
                        .step_by(5.0),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Hit Chance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.combat.aimbot_hit_chance, 1.0..=100.0)
                        .suffix("%")
                        .step_by(1.0),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            changed |= ui
                .checkbox(&mut cfg.combat.aimbot_draw_fov, "Draw FOV Circle")
                .changed();
            changed |= ui
                .checkbox(&mut cfg.combat.aimbot_show_target, "Highlight Locked Bone")
                .changed();
        });
        if cfg.combat.aimbot_show_target {
            ui.horizontal(|ui| {
                ui.label("Indicator Size:");
                changed |= ui
                    .add(egui::Slider::new(&mut cfg.combat.aimbot_target_size, 2.0..=12.0))
                    .changed();
                ui.label("Color:");
                changed |= ui
                    .color_edit_button_rgba_unmultiplied(&mut cfg.combat.aimbot_target_color)
                    .changed();
            });
        }
        changed
    }

    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        if !cfg.combat.magic_bullet {
            AIMBOT_HAS_TARGET.store(false, Ordering::Release);
            return;
        }

        unsafe {
            let cam = functions::camera_get_main();
            if !is_valid_address(cam) {
                AIMBOT_HAS_TARGET.store(false, Ordering::Release);
                return;
            }

            let bft = functions::player_get_bifacial_transform(local_player);
            let Some(my_pos) = functions::bifacial_get_position(bft) else {
                AIMBOT_HAS_TARGET.store(false, Ordering::Release);
                return;
            };

            let zoom = functions::get_scope_zoom(local_player);
            let sw = functions::screen_width().max(1) as f32;
            let sh = functions::screen_height().max(1) as f32;
            let center_x = sw * 0.5;
            let center_y = sh * 0.5;

            let bone_idx = cfg.combat.aimbot_bone.min(functions::BONE_PATHS.len() - 1);
            let bone_path = functions::BONE_PATHS[bone_idx];
            let max_dist = cfg.combat.aimbot_max_distance;
            let max_fov = cfg.combat.aimbot_fov;

            let players = world::all_alive_players();
            let mut best_screen_dist = max_fov;
            let mut best_pos: Option<Vector3> = None;

            for p in players {
                if p == local_player {
                    continue;
                }
                if read_obj_field::<usize>(p, "Corpse").unwrap_or(0) != 0 {
                    continue;
                }

                let Some(bone_pos) = functions::player_get_bone_pos(p, bone_path) else {
                    continue;
                };

                let world_dist = my_pos.distance(&bone_pos);
                if world_dist > max_dist {
                    continue;
                }

                let Some(screen_pt) = functions::world_to_screen_scaled(cam, bone_pos, zoom) else {
                    continue;
                };

                let dx = screen_pt.x - center_x;
                let dy = screen_pt.y - center_y;
                let screen_dist = (dx * dx + dy * dy).sqrt();
                if screen_dist <= best_screen_dist {
                    best_screen_dist = screen_dist;
                    best_pos = Some(bone_pos);
                }
            }

            if let Some(pos) = best_pos {
                AIMBOT_TARGET_X.store(pos.x.to_bits(), Ordering::Relaxed);
                AIMBOT_TARGET_Y.store(pos.y.to_bits(), Ordering::Relaxed);
                AIMBOT_TARGET_Z.store(pos.z.to_bits(), Ordering::Relaxed);
                AIMBOT_HAS_TARGET.store(true, Ordering::Release);
            } else {
                AIMBOT_HAS_TARGET.store(false, Ordering::Release);
            }
        }
    }

    fn on_raid_exit(&mut self) {
        AIMBOT_HAS_TARGET.store(false, Ordering::Release);
    }
}

pub fn render_aimbot_overlay(ctx: &egui::Context) {
    let (enabled, draw_fov, fov_radius, show_target, target_size, target_color) =
        config::read(|cfg| {
            (
                cfg.combat.magic_bullet,
                cfg.combat.aimbot_draw_fov,
                cfg.combat.aimbot_fov,
                cfg.combat.aimbot_show_target,
                cfg.combat.aimbot_target_size,
                cfg.combat.aimbot_target_color,
            )
        });

    if !enabled || !world::is_in_game() {
        return;
    }

    let screen_rect = ctx.screen_rect();
    let center = screen_rect.center();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("dank_aimbot_overlay"),
    ));

    let col = Color32::from_rgba_unmultiplied(
        (target_color[0].clamp(0.0, 1.0) * 255.0) as u8,
        (target_color[1].clamp(0.0, 1.0) * 255.0) as u8,
        (target_color[2].clamp(0.0, 1.0) * 255.0) as u8,
        (target_color[3].clamp(0.0, 1.0) * 255.0) as u8,
    );

    if draw_fov {
        let fov_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 90);
        painter.circle_stroke(center, fov_radius, Stroke::new(1.2_f32, fov_col));
    }

    if show_target {
        if let Some(target_world) = active_magic_bullet_target() {
            unsafe {
                let cam = functions::camera_get_main();
                let Some(local_player) = world::local_player() else {
                    return;
                };
                if is_valid_address(cam) {
                    let zoom = functions::get_scope_zoom(local_player);
                    if let Some(sp) = functions::world_to_screen_scaled(cam, target_world, zoom) {
                        let pt = Pos2::new(sp.x, sp.y);
                        painter.circle_filled(
                            pt,
                            target_size + 1.5,
                            Color32::from_black_alpha(180),
                        );
                        painter.circle_filled(pt, target_size, col);
                    }
                }
            }
        }
    }
}
