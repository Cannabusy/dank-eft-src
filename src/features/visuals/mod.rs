use crate::core::config::{self, AppConfig, VisualsConfig};
use crate::features::{Feature, FeatureGroup, FeatureTab};
use crate::game::{constants::wild_spawn_type, functions, world};
use crate::il2cpp::api::{self, read_obj_field, write_obj_field};
use crate::il2cpp::types::{Il2CppArrayHeader, Il2CppClass, Il2CppObject, Il2CppString, Vector3};
use crate::memory::ptr::{is_unity_object_alive, is_valid_address, read_val};
use egui::{Align2, Color32, FontFamily, FontId, Pos2, Rect, Stroke, Vec2};
use std::sync::atomic::{AtomicUsize, Ordering};

static CORPSE_CLASS: AtomicUsize = AtomicUsize::new(0);
static OBSERVED_CORPSE_CLASS: AtomicUsize = AtomicUsize::new(0);
static LOOT_ITEM_CLASS: AtomicUsize = AtomicUsize::new(0);
static OBSERVED_LOOT_ITEM_CLASS: AtomicUsize = AtomicUsize::new(0);
static ITEM_CONTROLLER_CLASS: AtomicUsize = AtomicUsize::new(0);
static LOOT_CONTAINER_CLASS: AtomicUsize = AtomicUsize::new(0);

pub fn register_all(reg: &mut crate::features::FeatureRegistry) {
    // Player & AI ESP
    reg.register(Box::new(PlayerEspFeature));

    // World & Loot ESP
    reg.register(Box::new(LootEspFeature));
    reg.register(Box::new(ContainerEspFeature));
    reg.register(Box::new(CorpseEspFeature));
    reg.register(Box::new(QuestEspFeature));
    reg.register(Box::new(WaypointEspFeature));

    // Vision & Camera Effects
    reg.register(Box::new(NightVisionFeature::default()));
    reg.register(Box::new(ThermalVisionFeature::default()));
    reg.register(Box::new(NoVisorFeature::default()));
}

unsafe fn camera_manager_instance() -> Option<usize> {
    let cm_klass = api::find_class("EFT.CameraControl", "CameraManager");
    if cm_klass.is_null() {
        return None;
    }
    let sf = (*cm_klass).static_fields as usize;
    if !is_valid_address(sf) {
        return None;
    }
    let inst =
        api::read_static_field::<usize>(cm_klass, "instance").or_else(|| read_val::<usize>(sf))?;
    if is_valid_address(inst) {
        Some(inst)
    } else {
        None
    }
}

pub struct PlayerEspFeature;

impl Feature for PlayerEspFeature {
    fn id(&self) -> &'static str {
        "visuals.player_esp"
    }
    fn name(&self) -> &'static str {
        "Player & Bot ESP"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsPlayers
    }
    fn description(&self) -> &'static str {
        "Renders live role labels, distances, 2D boxes, and 25-segment bone skeletons for PMCs, Scavs, and Bosses."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_players
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_players = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            changed |= ui
                .checkbox(&mut cfg.visuals.esp_players_names, "Draw Names & Distance")
                .changed();
            changed |= ui
                .checkbox(&mut cfg.visuals.esp_players_bones, "Draw Skeletons")
                .changed();
            changed |= ui
                .checkbox(&mut cfg.visuals.esp_players_boxes, "Draw 2D Box")
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Max Player Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.visuals.esp_players_max_dist, 50.0..=1500.0)
                        .suffix(" m")
                        .step_by(10.0),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("ESP Font Scale:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.visuals.esp_font_scale, 0.7..=2.0)
                        .suffix("x")
                        .step_by(0.05),
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut cfg.visuals.esp_disable_in_inventory,
                    "Hide In Inventory",
                )
                .changed();
        });

        ui.add_space(4.0);
        ui.label("Role Filters & Colors:");
        egui::Grid::new("esp_role_filters_grid")
            .num_columns(3)
            .spacing([14.0, 6.0])
            .show(ui, |ui| {
                changed |= role_filter_cell(
                    ui,
                    "PMCs",
                    &mut cfg.visuals.esp_players_pmcs,
                    &mut cfg.visuals.esp_color_pmcs,
                );
                changed |= role_filter_cell(
                    ui,
                    "Scavs",
                    &mut cfg.visuals.esp_players_scavs,
                    &mut cfg.visuals.esp_color_scavs,
                );
                changed |= role_filter_cell(
                    ui,
                    "Sniper Scavs",
                    &mut cfg.visuals.esp_players_sniper_scavs,
                    &mut cfg.visuals.esp_color_sniper_scavs,
                );
                ui.end_row();

                changed |= role_filter_cell(
                    ui,
                    "Raiders",
                    &mut cfg.visuals.esp_players_raiders,
                    &mut cfg.visuals.esp_color_raiders,
                );
                changed |= role_filter_cell(
                    ui,
                    "Rogues",
                    &mut cfg.visuals.esp_players_rogues,
                    &mut cfg.visuals.esp_color_rogues,
                );
                changed |= role_filter_cell(
                    ui,
                    "Cultists",
                    &mut cfg.visuals.esp_players_cultists,
                    &mut cfg.visuals.esp_color_cultists,
                );
                ui.end_row();

                changed |= role_filter_cell(
                    ui,
                    "Bosses",
                    &mut cfg.visuals.esp_players_bosses,
                    &mut cfg.visuals.esp_color_bosses,
                );
                changed |= role_filter_cell(
                    ui,
                    "Boss Guards",
                    &mut cfg.visuals.esp_players_boss_guards,
                    &mut cfg.visuals.esp_color_boss_guards,
                );
                changed |= role_filter_cell(
                    ui,
                    "Others",
                    &mut cfg.visuals.esp_players_other,
                    &mut cfg.visuals.esp_color_other,
                );
                ui.end_row();
            });

        changed
    }
}

fn role_filter_cell(
    ui: &mut egui::Ui,
    label: &str,
    enabled: &mut bool,
    color: &mut [f32; 4],
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= ui.color_edit_button_rgba_unmultiplied(color).changed();
        changed |= ui.checkbox(enabled, label).changed();
    });
    changed
}

pub struct LootEspFeature;

impl Feature for LootEspFeature {
    fn id(&self) -> &'static str {
        "visuals.loot_esp"
    }
    fn name(&self) -> &'static str {
        "Ground Loot ESP"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsWorld
    }
    fn description(&self) -> &'static str {
        "Displays loose ground loot items, stack counts, and distances with optional keyword filtering."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_items
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_items = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Max Loot Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.visuals.esp_items_max_dist, 10.0..=1000.0)
                        .suffix(" m")
                        .step_by(5.0),
                )
                .changed();
            ui.label("Color:");
            changed |= ui
                .color_edit_button_rgba_unmultiplied(&mut cfg.visuals.esp_color_items)
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Filter (comma-separated):");
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut cfg.visuals.esp_item_filter)
                        .hint_text("e.g. ledx, gpu, keycard..."),
                )
                .changed();
        });
        changed
    }
}

pub struct ContainerEspFeature;

impl Feature for ContainerEspFeature {
    fn id(&self) -> &'static str {
        "visuals.container_esp"
    }
    fn name(&self) -> &'static str {
        "Loot Container ESP"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsWorld
    }
    fn description(&self) -> &'static str {
        "Highlights safes, crates, jackets, and stashes along with their nested contents."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_containers
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_containers = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            changed |= ui
                .checkbox(&mut cfg.visuals.esp_containers_names, "Show Container Name")
                .changed();
            changed |= ui
                .checkbox(&mut cfg.visuals.esp_containers_contents, "Show Contents")
                .changed();
            ui.label("Color:");
            changed |= ui
                .color_edit_button_rgba_unmultiplied(&mut cfg.visuals.esp_color_containers)
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Max Container Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.visuals.esp_containers_max_dist, 10.0..=500.0)
                        .suffix(" m")
                        .step_by(5.0),
                )
                .changed();
        });
        changed
    }
}

pub struct CorpseEspFeature;

impl Feature for CorpseEspFeature {
    fn id(&self) -> &'static str {
        "visuals.corpse_esp"
    }
    fn name(&self) -> &'static str {
        "Corpse ESP"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsWorld
    }
    fn description(&self) -> &'static str {
        "Marks eliminated PMC, Scav, and Boss corpses in the world with distance."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_corpses
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_corpses = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Max Corpse Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.visuals.esp_corpses_max_dist, 10.0..=800.0)
                        .suffix(" m")
                        .step_by(5.0),
                )
                .changed();
            ui.label("Color:");
            changed |= ui
                .color_edit_button_rgba_unmultiplied(&mut cfg.visuals.esp_color_corpses)
                .changed();
        });
        changed
    }
}

pub struct QuestEspFeature;

impl Feature for QuestEspFeature {
    fn id(&self) -> &'static str {
        "visuals.quest_esp"
    }
    fn name(&self) -> &'static str {
        "Quest Item ESP"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsWorld
    }
    fn description(&self) -> &'static str {
        "Highlights special task and quest items spawned in the raid."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_quest
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_quest = enabled;
    }
}

pub struct WaypointEspFeature;

impl Feature for WaypointEspFeature {
    fn id(&self) -> &'static str {
        "visuals.waypoint_esp"
    }
    fn name(&self) -> &'static str {
        "Exfil & Transit Waypoints"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsWorld
    }
    fn description(&self) -> &'static str {
        "Displays live extraction zones and map-to-map transit points across the map."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.esp_exfils
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.esp_exfils = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        ui.checkbox(&mut cfg.visuals.esp_transits, "Include Map Transit Points")
            .changed()
    }
}

#[derive(Default)]
pub struct NightVisionFeature {
    was_active: bool,
}

impl Feature for NightVisionFeature {
    fn id(&self) -> &'static str {
        "visuals.night_vision"
    }
    fn name(&self) -> &'static str {
        "Night Vision"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsOptics
    }
    fn description(&self) -> &'static str {
        "Activates clean full-screen Night Vision on the main camera without NVG goggles or mask vignette."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.night_vision
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.night_vision = enabled;
    }
    fn on_tick(&mut self, _local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(cm) = camera_manager_instance() else {
                return;
            };
            let Some(nv) = read_obj_field::<usize>(cm, "<NightVision>k__BackingField") else {
                return;
            };
            if !is_valid_address(nv) {
                return;
            }

            if cfg.visuals.night_vision {
                let _ = write_obj_field::<bool>(nv, "_on", true);
                let _ = write_obj_field::<f32>(nv, "NoiseIntensity", 0.0);
                let _ = write_obj_field::<f32>(nv, "MaskSize", 10.0);
                self.was_active = true;
            } else if self.was_active {
                let _ = write_obj_field::<bool>(nv, "_on", false);
                self.was_active = false;
            }
        }
    }
    fn on_raid_exit(&mut self) {
        self.was_active = false;
    }
}

#[derive(Default)]
pub struct ThermalVisionFeature {
    was_active: bool,
}

impl Feature for ThermalVisionFeature {
    fn id(&self) -> &'static str {
        "visuals.thermal_vision"
    }
    fn name(&self) -> &'static str {
        "Thermal Vision"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsOptics
    }
    fn description(&self) -> &'static str {
        "Activates high-clarity, full-framerate Thermal Vision without motion blur, noise, or pixelation."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.thermal_vision
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.thermal_vision = enabled;
    }
    fn on_tick(&mut self, _local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(cm) = camera_manager_instance() else {
                return;
            };
            let Some(tv) = read_obj_field::<usize>(cm, "<ThermalVision>k__BackingField") else {
                return;
            };
            if !is_valid_address(tv) {
                return;
            }

            if cfg.visuals.thermal_vision {
                let _ = write_obj_field::<bool>(tv, "On", true);
                let _ = write_obj_field::<bool>(tv, "IsNoisy", false);
                let _ = write_obj_field::<bool>(tv, "IsFpsStuck", false);
                let _ = write_obj_field::<bool>(tv, "IsMotionBlurred", false);
                let _ = write_obj_field::<bool>(tv, "IsGlitch", false);
                let _ = write_obj_field::<bool>(tv, "IsPixelated", false);
                self.was_active = true;
            } else if self.was_active {
                let _ = write_obj_field::<bool>(tv, "On", false);
                self.was_active = false;
            }
        }
    }
    fn on_raid_exit(&mut self) {
        self.was_active = false;
    }
}

#[derive(Default)]
pub struct NoVisorFeature {
    was_active: bool,
}

impl Feature for NoVisorFeature {
    fn id(&self) -> &'static str {
        "visuals.no_visor"
    }
    fn name(&self) -> &'static str {
        "No Visor Overlay"
    }
    fn tab(&self) -> FeatureTab {
        FeatureTab::Visuals
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::VisualsOptics
    }
    fn description(&self) -> &'static str {
        "Removes helmet faceshield glass blur, scratches, and bullet cracks while keeping ballistic protection."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.visuals.no_visor
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.visuals.no_visor = enabled;
    }
    fn on_tick(&mut self, _local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(cm) = camera_manager_instance() else {
                return;
            };
            let Some(visor) = read_obj_field::<usize>(cm, "<VisorEffect>k__BackingField") else {
                return;
            };
            if !is_valid_address(visor) {
                return;
            }

            if cfg.visuals.no_visor {
                let _ = write_obj_field::<f32>(visor, "Intensity", 0.0);
                self.was_active = true;
            } else if self.was_active {
                let _ = write_obj_field::<f32>(visor, "Intensity", 1.0);
                self.was_active = false;
            }
        }
    }
    fn on_raid_exit(&mut self) {
        self.was_active = false;
    }
}

fn rgba_to_color32(c: [f32; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (c[0].clamp(0.0, 1.0) * 255.0) as u8,
        (c[1].clamp(0.0, 1.0) * 255.0) as u8,
        (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        (c[3].clamp(0.0, 1.0) * 255.0) as u8,
    )
}

fn draw_outlined_text(
    painter: &egui::Painter,
    pos: Pos2,
    text: &str,
    font_size: f32,
    color: Color32,
) {
    let font = FontId::new(font_size, FontFamily::Proportional);
    let shadow = Color32::from_black_alpha(220);
    for (dx, dy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        painter.text(
            Pos2::new(pos.x + dx, pos.y + dy),
            Align2::CENTER_TOP,
            text,
            font.clone(),
            shadow,
        );
    }
    painter.text(pos, Align2::CENTER_TOP, text, font, color);
}

fn should_draw_role(role: i32, v: &VisualsConfig) -> Option<Color32> {
    if wild_spawn_type::is_pmc(role) {
        return v.esp_players_pmcs.then(|| rgba_to_color32(v.esp_color_pmcs));
    }
    if wild_spawn_type::is_sniper_scav(role) {
        return v
            .esp_players_sniper_scavs
            .then(|| rgba_to_color32(v.esp_color_sniper_scavs));
    }
    if wild_spawn_type::is_scav(role) {
        return v
            .esp_players_scavs
            .then(|| rgba_to_color32(v.esp_color_scavs));
    }
    if wild_spawn_type::is_raider(role) {
        return v
            .esp_players_raiders
            .then(|| rgba_to_color32(v.esp_color_raiders));
    }
    if wild_spawn_type::is_rogue(role) {
        return v
            .esp_players_rogues
            .then(|| rgba_to_color32(v.esp_color_rogues));
    }
    if wild_spawn_type::is_cultist(role) {
        return v
            .esp_players_cultists
            .then(|| rgba_to_color32(v.esp_color_cultists));
    }
    if wild_spawn_type::is_boss(role) {
        return v
            .esp_players_bosses
            .then(|| rgba_to_color32(v.esp_color_bosses));
    }
    if wild_spawn_type::is_boss_guard(role) {
        return v
            .esp_players_boss_guards
            .then(|| rgba_to_color32(v.esp_color_boss_guards));
    }
    v.esp_players_other
        .then(|| rgba_to_color32(v.esp_color_other))
}

pub fn render_esp_overlay(ctx: &egui::Context) {
    let v = config::read(|cfg| cfg.visuals.clone());
    let any_esp = v.esp_players
        || v.esp_items
        || v.esp_containers
        || v.esp_corpses
        || v.esp_quest
        || v.esp_exfils;
    if !any_esp {
        return;
    }

    let Some(gw) = world::game_world() else {
        return;
    };
    let Some(local_player) = world::local_player() else {
        return;
    };

    unsafe {
        if v.esp_disable_in_inventory
            && read_obj_field::<bool>(local_player, "_isInventoryOpened").unwrap_or(false)
        {
            return;
        }

        let cam = functions::camera_get_main();
        if !is_valid_address(cam) {
            return;
        }

        let zoom = functions::get_scope_zoom(local_player);
        let cam_origin = read_obj_field::<usize>(local_player, "<CameraPosition>k__BackingField")
            .and_then(|tr| functions::transform_get_position(tr))
            .or_else(|| {
                let bft = functions::player_get_bifacial_transform(local_player);
                functions::bifacial_get_position(bft)
            })
            .unwrap_or_default();

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            egui::Id::new("dank_esp_overlay"),
        ));
        let font_size = (13.0 * v.esp_font_scale).clamp(9.0, 28.0);

        if v.esp_exfils {
            render_waypoints(&painter, gw, cam, cam_origin, zoom, font_size, &v);
        }
        if v.esp_quest || v.esp_items || v.esp_corpses {
            render_loot_and_corpses(&painter, gw, cam, cam_origin, zoom, font_size, &v);
        }
        if v.esp_containers {
            render_containers(&painter, gw, cam, cam_origin, zoom, font_size, &v);
        }
        if v.esp_players {
            render_players(
                &painter,
                local_player,
                cam,
                cam_origin,
                zoom,
                font_size,
                &v,
            );
        }
    }
}

unsafe fn render_players(
    painter: &egui::Painter,
    local_player: usize,
    cam: usize,
    cam_origin: Vector3,
    zoom: f32,
    font_size: f32,
    v: &VisualsConfig,
) {
    let players = world::all_alive_players();
    for p in players {
        if p == local_player {
            continue;
        }
        if read_obj_field::<usize>(p, "Corpse").unwrap_or(0) != 0 {
            continue;
        }

        let bft = functions::player_get_bifacial_transform(p);
        let Some(pos) = functions::bifacial_get_position(bft) else {
            continue;
        };
        let dist = cam_origin.distance(&pos);
        if dist > v.esp_players_max_dist {
            continue;
        }

        let role = read_obj_field::<usize>(p, "<Profile>k__BackingField")
            .and_then(|prof| read_obj_field::<usize>(prof, "Info"))
            .and_then(|info| {
                read_obj_field::<usize>(info, "<Settings>k__BackingField")
                    .or_else(|| read_obj_field::<usize>(info, "Settings"))
            })
            .and_then(|s| read_obj_field::<i32>(s, "Role"))
            .unwrap_or(-1);

        let Some(color) = should_draw_role(role, v) else {
            continue;
        };

        if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) {
            if v.esp_players_names {
                let role_label = wild_spawn_type::role_name(role);
                let text = format!("{role_label} [{dist:.0}m]");
                draw_outlined_text(painter, Pos2::new(sp.x, sp.y), &text, font_size, color);
            }

            if v.esp_players_boxes {
                let head_world = functions::player_get_bone_pos(p, functions::BONE_PATHS[0])
                    .unwrap_or(Vector3::new(pos.x, pos.y + 1.65, pos.z));
                let top_world = Vector3::new(head_world.x, head_world.y + 0.18, head_world.z);
                if let Some(top_sp) = functions::world_to_screen_scaled(cam, top_world, zoom) {
                    let h = (sp.y - top_sp.y).abs().max(12.0);
                    let w = h * 0.52;
                    let rect = Rect::from_min_size(
                        Pos2::new(sp.x - w * 0.5, top_sp.y),
                        Vec2::new(w, h),
                    );
                    painter.rect_stroke(
                        rect,
                        2.0,
                        Stroke::new(2.5_f32, Color32::from_black_alpha(190)),
                    );
                    painter.rect_stroke(rect, 2.0, Stroke::new(1.2_f32, color));
                }
            }
        }

        if v.esp_players_bones {
            if let Some(pts) = functions::player_get_skeleton_screen_points(p, cam, zoom) {
                for &(i0, i1) in functions::SKELETON_EDGES {
                    if let (Some(p0), Some(p1)) = (pts[i0], pts[i1]) {
                        painter.line_segment(
                            [Pos2::new(p0.x, p0.y), Pos2::new(p1.x, p1.y)],
                            Stroke::new(1.3_f32, color),
                        );
                    }
                }
            }
        }
    }
}

unsafe fn cached_class(slot: &AtomicUsize, ns: &str, name: &str) -> *mut Il2CppClass {
    let cur = slot.load(Ordering::Relaxed);
    if cur != 0 {
        return cur as *mut Il2CppClass;
    }
    let k = api::find_class(ns, name);
    if !k.is_null() {
        slot.store(k as usize, Ordering::Relaxed);
    }
    k
}

fn matches_item_filter(filter: &str, item_name: &str) -> bool {
    let trimmed = filter.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower_name = item_name.to_ascii_lowercase();
    for tok in trimmed.split(',') {
        let t = tok.trim().to_ascii_lowercase();
        if !t.is_empty() && lower_name.contains(&t) {
            return true;
        }
    }
    false
}

unsafe fn render_loot_and_corpses(
    painter: &egui::Painter,
    gw: usize,
    cam: usize,
    cam_origin: Vector3,
    zoom: f32,
    font_size: f32,
    v: &VisualsConfig,
) {
    let Some(loot_list) = read_obj_field::<usize>(gw, "LootList") else {
        return;
    };
    if !is_valid_address(loot_list) {
        return;
    }
    let items_arr = read_obj_field::<usize>(loot_list, "_items")
        .or_else(|| read_val::<usize>(loot_list + 0x10))
        .unwrap_or(0);
    let size = read_obj_field::<i32>(loot_list, "_size")
        .or_else(|| read_val::<i32>(loot_list + 0x18))
        .unwrap_or(0);
    if !is_valid_address(items_arr) || size <= 0 {
        return;
    }

    let header = &*(items_arr as *const Il2CppArrayHeader);
    let count = (size as usize).min(header.max_length).min(2048);
    let data_base = items_arr + std::mem::size_of::<Il2CppArrayHeader>();

    let corpse_cls = cached_class(&CORPSE_CLASS, "EFT.Interactive", "Corpse");
    let obs_corpse_cls = cached_class(&OBSERVED_CORPSE_CLASS, "EFT.Interactive", "ObservedCorpse");
    let loot_cls = cached_class(&LOOT_ITEM_CLASS, "EFT.Interactive", "LootItem");
    let obs_loot_cls =
        cached_class(&OBSERVED_LOOT_ITEM_CLASS, "EFT.Interactive", "ObservedLootItem");

    let item_color = rgba_to_color32(v.esp_color_items);
    let corpse_color = rgba_to_color32(v.esp_color_corpses);
    let quest_color = Color32::from_rgb(235, 75, 255);

    for i in 0..count {
        let Some(obj_ptr) = read_val::<usize>(data_base + i * std::mem::size_of::<usize>()) else {
            continue;
        };
        if !is_valid_address(obj_ptr) {
            continue;
        }
        let klass = (*(obj_ptr as *const Il2CppObject)).klass;
        if klass.is_null() {
            continue;
        }

        // 1. Corpse / ObservedCorpse
        if klass == corpse_cls || klass == obs_corpse_cls {
            if !v.esp_corpses {
                continue;
            }
            let pelvis = read_obj_field::<usize>(obj_ptr, "_pelvis").unwrap_or(0);
            let tr = if is_unity_object_alive(pelvis) {
                pelvis
            } else {
                functions::component_get_transform(obj_ptr)
            };
            let Some(pos) = functions::transform_get_position(tr) else {
                continue;
            };
            let dist = cam_origin.distance(&pos);
            if dist > v.esp_corpses_max_dist {
                continue;
            }
            if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) {
                let label = format!("Corpse [{dist:.0}m]");
                draw_outlined_text(painter, Pos2::new(sp.x, sp.y), &label, font_size, corpse_color);
            }
            continue;
        }

        // 2. LootItem / ObservedLootItem
        if klass == loot_cls || klass == obs_loot_cls {
            if !v.esp_items && !v.esp_quest {
                continue;
            }
            let Some(logic_item) = read_obj_field::<usize>(obj_ptr, "_item") else {
                continue;
            };
            if !is_valid_address(logic_item) {
                continue;
            }
            let Some(tmpl) = read_obj_field::<usize>(logic_item, "<Template>k__BackingField") else {
                continue;
            };
            if !is_valid_address(tmpl) {
                continue;
            }

            let is_quest = read_obj_field::<bool>(tmpl, "QuestItem").unwrap_or(false);
            if is_quest && v.esp_quest {
                let tr = functions::component_get_transform(obj_ptr);
                if let Some(pos) = functions::transform_get_position(tr) {
                    let dist = cam_origin.distance(&pos);
                    if dist <= 300.0 {
                        if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) {
                            let name = functions::item_template_short_name(tmpl)
                                .unwrap_or_else(|| "Quest Item".to_string());
                            let label = format!("[Quest] {name} [{dist:.0}m]");
                            draw_outlined_text(
                                painter,
                                Pos2::new(sp.x, sp.y),
                                &label,
                                font_size,
                                quest_color,
                            );
                        }
                    }
                }
                continue;
            }

            if !v.esp_items {
                continue;
            }
            let tr = functions::component_get_transform(obj_ptr);
            let Some(pos) = functions::transform_get_position(tr) else {
                continue;
            };
            let dist = cam_origin.distance(&pos);
            if dist > v.esp_items_max_dist {
                continue;
            }
            let Some(name) = functions::item_template_short_name(tmpl) else {
                continue;
            };
            if !matches_item_filter(&v.esp_item_filter, &name) {
                continue;
            }
            if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) {
                let stack = read_obj_field::<i32>(logic_item, "StackObjectsCount").unwrap_or(1);
                let label = if stack > 1 {
                    format!("{stack}x {name} [{dist:.0}m]")
                } else {
                    format!("{name} [{dist:.0}m]")
                };
                draw_outlined_text(painter, Pos2::new(sp.x, sp.y), &label, font_size, item_color);
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
struct ItemOwnerDictEntry {
    hash_code: i32,
    next: i32,
    key: usize,
    val_transform: usize,
    val_do_not_validate: usize,
    val_item_owner: usize,
}

unsafe fn render_containers(
    painter: &egui::Painter,
    gw: usize,
    cam: usize,
    cam_origin: Vector3,
    zoom: f32,
    font_size: f32,
    v: &VisualsConfig,
) {
    let item_ctrl_cls =
        cached_class(&ITEM_CONTROLLER_CLASS, "EFT.InventoryLogic", "ItemController");
    let loot_cont_cls = cached_class(&LOOT_CONTAINER_CLASS, "EFT.InventoryLogic", "LootContainer");
    if item_ctrl_cls.is_null() || loot_cont_cls.is_null() {
        return;
    }

    let Some(item_owners) = read_obj_field::<usize>(gw, "ItemOwners") else {
        return;
    };
    if !is_valid_address(item_owners) {
        return;
    }
    let Some(entries_arr) = read_obj_field::<usize>(item_owners, "_entries") else {
        return;
    };
    if !is_valid_address(entries_arr) {
        return;
    }

    let header = &*(entries_arr as *const Il2CppArrayHeader);
    let count = header.max_length.min(1024);
    let data_base = entries_arr + std::mem::size_of::<Il2CppArrayHeader>();
    let color = rgba_to_color32(v.esp_color_containers);

    for i in 0..count {
        let entry_addr = data_base + i * std::mem::size_of::<ItemOwnerDictEntry>();
        let Some(entry) = read_val::<ItemOwnerDictEntry>(entry_addr) else {
            break;
        };
        if entry.hash_code < 0 || !is_valid_address(entry.key) {
            continue;
        }
        let owner_klass = (*(entry.key as *const Il2CppObject)).klass;
        if owner_klass != item_ctrl_cls {
            continue;
        }
        let Some(root_item) = read_obj_field::<usize>(entry.key, "<RootItem>k__BackingField")
        else {
            continue;
        };
        if !is_valid_address(root_item)
            || (*(root_item as *const Il2CppObject)).klass != loot_cont_cls
        {
            continue;
        }
        if !is_unity_object_alive(entry.val_transform) {
            continue;
        }
        let Some(pos) = functions::transform_get_position(entry.val_transform) else {
            continue;
        };
        let dist = cam_origin.distance(&pos);
        if dist > v.esp_containers_max_dist {
            continue;
        }
        let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) else {
            continue;
        };

        let mut cur_y = sp.y;
        if v.esp_containers_names {
            if let Some(root_tmpl) = read_obj_field::<usize>(root_item, "<Template>k__BackingField")
            {
                if let Some(cname) = functions::item_template_short_name(root_tmpl) {
                    let label = format!("{cname} [{dist:.0}m]");
                    draw_outlined_text(painter, Pos2::new(sp.x, cur_y), &label, font_size, color);
                    cur_y += font_size + 2.0;
                }
            }
        }

        if v.esp_containers_contents {
            if let Some(grids_arr) = read_obj_field::<usize>(root_item, "Grids") {
                if is_valid_address(grids_arr) {
                    let gh = &*(grids_arr as *const Il2CppArrayHeader);
                    let g_count = gh.max_length.min(16);
                    let g_base = grids_arr + std::mem::size_of::<Il2CppArrayHeader>();
                    for g in 0..g_count {
                        let Some(grid) = read_val::<usize>(g_base + g * std::mem::size_of::<usize>())
                        else {
                            continue;
                        };
                        if !is_valid_address(grid) {
                            continue;
                        }
                        let Some(ic) =
                            read_obj_field::<usize>(grid, "<ItemCollection>k__BackingField")
                        else {
                            continue;
                        };
                        let Some(list) = read_obj_field::<usize>(ic, "ItemsList") else {
                            continue;
                        };
                        let Some(arr) = read_obj_field::<usize>(list, "_items") else {
                            continue;
                        };
                        let list_sz = read_obj_field::<i32>(list, "_size").unwrap_or(0);
                        if !is_valid_address(arr) || list_sz <= 0 {
                            continue;
                        }
                        let ih = &*(arr as *const Il2CppArrayHeader);
                        let i_count = (list_sz as usize).min(ih.max_length).min(32);
                        let i_base = arr + std::mem::size_of::<Il2CppArrayHeader>();
                        for k in 0..i_count {
                            let Some(item) =
                                read_val::<usize>(i_base + k * std::mem::size_of::<usize>())
                            else {
                                continue;
                            };
                            if !is_valid_address(item) {
                                continue;
                            }
                            let Some(tmpl) =
                                read_obj_field::<usize>(item, "<Template>k__BackingField")
                            else {
                                continue;
                            };
                            let Some(iname) = functions::item_template_short_name(tmpl) else {
                                continue;
                            };
                            if !matches_item_filter(&v.esp_item_filter, &iname) {
                                continue;
                            }
                            let stack = read_obj_field::<i32>(item, "StackObjectsCount").unwrap_or(1);
                            let line = if stack > 1 {
                                format!("-> {stack}x {iname}")
                            } else {
                                format!("-> {iname}")
                            };
                            draw_outlined_text(
                                painter,
                                Pos2::new(sp.x, cur_y),
                                &line,
                                (font_size - 1.0).max(9.0),
                                color,
                            );
                            cur_y += font_size;
                        }
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
struct TransitDictEntry {
    hash_code: i32,
    next: i32,
    key: i32,
    _pad: i32,
    value: usize,
}

unsafe fn render_waypoints(
    painter: &egui::Painter,
    gw: usize,
    cam: usize,
    cam_origin: Vector3,
    zoom: f32,
    font_size: f32,
    v: &VisualsConfig,
) {
    let exfil_color = Color32::from_rgb(90, 255, 130);
    let transit_color = Color32::from_rgb(255, 175, 65);

    if let Some(exfil_ctrl) = read_obj_field::<usize>(gw, "<ExfiltrationController>k__BackingField")
    {
        if is_valid_address(exfil_ctrl) {
            if let Some(arr) =
                read_obj_field::<usize>(exfil_ctrl, "<ExfiltrationPoints>k__BackingField")
            {
                if is_valid_address(arr) {
                    let h = &*(arr as *const Il2CppArrayHeader);
                    let count = h.max_length.min(64);
                    let base = arr + std::mem::size_of::<Il2CppArrayHeader>();
                    for i in 0..count {
                        let Some(pt) = read_val::<usize>(base + i * std::mem::size_of::<usize>())
                        else {
                            continue;
                        };
                        if !is_valid_address(pt) {
                            continue;
                        }
                        let Some(settings) = read_obj_field::<usize>(pt, "Settings") else {
                            continue;
                        };
                        if !is_valid_address(settings) {
                            continue;
                        }
                        let name_ptr = read_obj_field::<*const Il2CppString>(settings, "Name")
                            .unwrap_or(std::ptr::null());
                        let Some(name) = functions::localize_il2cpp_string(name_ptr) else {
                            continue;
                        };
                        let tr = functions::component_get_transform(pt);
                        let Some(pos) = functions::transform_get_position(tr) else {
                            continue;
                        };
                        let dist = cam_origin.distance(&pos);
                        if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom) {
                            let label = format!("[EXFIL] {name} [{dist:.0}m]");
                            draw_outlined_text(
                                painter,
                                Pos2::new(sp.x, sp.y),
                                &label,
                                font_size,
                                exfil_color,
                            );
                        }
                    }
                }
            }
        }
    }

    if v.esp_transits {
        if let Some(tc) = read_obj_field::<usize>(gw, "<TransitController>k__BackingField") {
            if is_valid_address(tc) {
                if let Some(dict) = read_obj_field::<usize>(tc, "pointsById") {
                    if let Some(entries) = read_obj_field::<usize>(dict, "_entries") {
                        if is_valid_address(entries) {
                            let h = &*(entries as *const Il2CppArrayHeader);
                            let count = h.max_length.min(64);
                            let base = entries + std::mem::size_of::<Il2CppArrayHeader>();
                            for i in 0..count {
                                let entry_addr = base + i * std::mem::size_of::<TransitDictEntry>();
                                let Some(entry) = read_val::<TransitDictEntry>(entry_addr) else {
                                    break;
                                };
                                if entry.hash_code < 0 || !is_valid_address(entry.value) {
                                    continue;
                                }
                                let Some(params) =
                                    read_obj_field::<usize>(entry.value, "parameters")
                                else {
                                    continue;
                                };
                                if !is_valid_address(params) {
                                    continue;
                                }
                                let desc_ptr =
                                    read_obj_field::<*const Il2CppString>(params, "description")
                                        .or_else(|| {
                                            read_obj_field::<*const Il2CppString>(params, "name")
                                        })
                                        .unwrap_or(std::ptr::null());
                                let Some(desc) = functions::localize_il2cpp_string(desc_ptr) else {
                                    continue;
                                };
                                let tr = functions::component_get_transform(entry.value);
                                let Some(pos) = functions::transform_get_position(tr) else {
                                    continue;
                                };
                                let dist = cam_origin.distance(&pos);
                                if let Some(sp) = functions::world_to_screen_scaled(cam, pos, zoom)
                                {
                                    let label = format!("[TRANSIT] {desc} [{dist:.0}m]");
                                    draw_outlined_text(
                                        painter,
                                        Pos2::new(sp.x, sp.y),
                                        &label,
                                        font_size,
                                        transit_color,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
