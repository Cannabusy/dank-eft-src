use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};
use crate::game::{constants, functions, world};
use crate::il2cpp::api::read_obj_field;
use crate::il2cpp::types::Vector3;
use crate::memory::ptr::is_valid_address;

pub struct MassEliminationFeature;

const KILL_SCOPE_LABELS: &[&str] = &[
    "All AI",
    "AI Scavs",
    "AI PMCs & Raiders",
    "AI Bosses & Guards",
    "Human Players",
];

impl Feature for MassEliminationFeature {
    fn id(&self) -> &'static str {
        "player.mass_elimination"
    }

    fn name(&self) -> &'static str {
        "Mass Eliminate Entities"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Actions
    }

    fn description(&self) -> &'static str {
        "Instantly eliminates all alive entities matching the selected target scope."
    }

    fn is_action(&self) -> bool {
        true
    }

    fn execute(&mut self, cfg: &mut AppConfig) {
        kill_entities_by_scope(cfg.player.mass_kill_scope);
    }

    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Target Scope:");
            let current_idx = cfg
                .player
                .mass_kill_scope
                .min(KILL_SCOPE_LABELS.len() - 1);
            egui::ComboBox::from_id_salt("mass_kill_scope_combo")
                .selected_text(KILL_SCOPE_LABELS[current_idx])
                .show_ui(ui, |ui| {
                    for (idx, label) in KILL_SCOPE_LABELS.iter().enumerate() {
                        if ui
                            .selectable_value(&mut cfg.player.mass_kill_scope, idx, *label)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
        });
        changed
    }
}

pub struct TeleportAllAiFeature;

impl Feature for TeleportAllAiFeature {
    fn id(&self) -> &'static str {
        "player.teleport_all_ai"
    }

    fn name(&self) -> &'static str {
        "Teleport All AI To Me"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Actions
    }

    fn description(&self) -> &'static str {
        "Freezes AI movement and teleports all alive bots 2.5m in front of you."
    }

    fn is_action(&self) -> bool {
        true
    }

    fn execute(&mut self, _cfg: &mut AppConfig) {
        teleport_all_ai_to_local_player();
    }
}

unsafe fn wild_spawn_type(player: usize) -> Option<i32> {
    let profile = read_obj_field::<usize>(player, "<Profile>k__BackingField")?;
    let info = read_obj_field::<usize>(profile, "Info")?;
    let settings = read_obj_field::<usize>(info, "Settings")?;
    read_obj_field::<i32>(settings, "Role")
}

pub fn kill_entities_by_scope(scope: usize) {
    let Some(local_player) = world::local_player() else {
        return;
    };
    let players = world::all_alive_players();
    let mut killed = 0usize;

    unsafe {
        for p in players {
            if p == local_player {
                continue;
            }
            if read_obj_field::<usize>(p, "Corpse").unwrap_or(0) != 0 {
                continue;
            }

            let is_ai = read_obj_field::<bool>(p, "<IsAI>k__BackingField").unwrap_or(true);
            let role = wild_spawn_type(p).unwrap_or(0);

            let matches = match scope {
                0 => is_ai,
                1 => is_ai && constants::wild_spawn_type::is_scav(role),
                2 => is_ai && constants::wild_spawn_type::is_pmc_or_raider(role),
                3 => is_ai && constants::wild_spawn_type::is_boss(role),
                4 => !is_ai,
                _ => false,
            };

            if matches {
                // EBodyPartColliderType::HeadCommon = 0
                functions::player_kill_me(p, 0, 99999.0);
                killed += 1;
            }
        }
    }

    crate::info!(
        "[MassElimination] Eliminated {} entities (scope={})",
        killed,
        scope
    );
}

pub fn teleport_all_ai_to_local_player() {
    let Some(local_player) = world::local_player() else {
        return;
    };

    unsafe {
        let bft = functions::player_get_bifacial_transform(local_player);
        let Some(my_pos) = functions::bifacial_get_position(bft) else {
            return;
        };
        let fwd = functions::bifacial_get_forward(bft).unwrap_or(Vector3::new(0.0, 0.0, 1.0));
        let target_pos = Vector3::new(
            my_pos.x + fwd.x * 2.5,
            my_pos.y + 0.25,
            my_pos.z + fwd.z * 2.5,
        );

        let players = world::all_alive_players();
        let mut count = 0usize;

        for p in players {
            if p == local_player {
                continue;
            }
            if read_obj_field::<usize>(p, "Corpse").unwrap_or(0) != 0 {
                continue;
            }
            let is_ai = read_obj_field::<bool>(p, "<IsAI>k__BackingField").unwrap_or(false);
            if !is_ai {
                continue;
            }

            // Stop bot pathing before teleporting
            if let Some(ai_data) = read_obj_field::<usize>(p, "<AIData>k__BackingField") {
                if let Some(bot_owner) = read_obj_field::<usize>(ai_data, "<BotOwner>k__BackingField")
                {
                    if is_valid_address(bot_owner) {
                        functions::bot_owner_stop_move(bot_owner);
                        functions::bot_owner_set_target_move_speed(bot_owner, 0.0);
                    }
                }
            }

            functions::player_teleport(p, target_pos, true);
            count += 1;
        }

        crate::info!("[TeleportAI] Teleported {} AI bots to local player", count);
    }
}

