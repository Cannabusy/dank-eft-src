pub mod combat;
pub mod player;
pub mod visuals;

use crate::core::config::{self, AppConfig};
use crate::core::keybinds;
use crate::core::state;
use crate::game::world;
use once_cell::sync::Lazy;
use parking_lot::Mutex;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum FeatureTab {
    Player,
    Combat,
    Visuals,
}

impl FeatureTab {
    pub fn label(&self) -> &'static str {
        match self {
            FeatureTab::Player => "Player",
            FeatureTab::Combat => "Combat",
            FeatureTab::Visuals => "Visuals",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum FeatureGroup {
    // Player tab groups
    CoreOffline,
    Survival,
    Movement,
    Camera,
    TimeAndPhysics,
    Utility,
    Actions,
    // Combat tab groups
    CombatWeapons,
    CombatAmmo,
    CombatAimbot,
    // Visuals tab groups
    VisualsPlayers,
    VisualsWorld,
    VisualsOptics,
}

impl FeatureGroup {
    pub fn label(&self) -> &'static str {
        match self {
            FeatureGroup::CoreOffline => "Core & Startup",
            FeatureGroup::Survival => "Health & Survival",
            FeatureGroup::Movement => "Movement & Flight",
            FeatureGroup::Camera => "Camera & View",
            FeatureGroup::TimeAndPhysics => "Time & Gravity",
            FeatureGroup::Utility => "Raid Utilities",
            FeatureGroup::Actions => "Instant Actions",
            FeatureGroup::CombatWeapons => "Weapon Handling",
            FeatureGroup::CombatAmmo => "Ammo & Durability",
            FeatureGroup::CombatAimbot => "Target Acquisition",
            FeatureGroup::VisualsPlayers => "Player & AI ESP",
            FeatureGroup::VisualsWorld => "Loot, Containers & World ESP",
            FeatureGroup::VisualsOptics => "Vision & Camera Effects",
        }
    }
}

pub trait Feature: Send {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn tab(&self) -> FeatureTab {
        FeatureTab::Player
    }
    fn group(&self) -> FeatureGroup;
    fn description(&self) -> &'static str;

    fn is_action(&self) -> bool {
        false
    }

    fn is_always_active(&self) -> bool {
        false
    }

    fn is_enabled(&self, _cfg: &AppConfig) -> bool {
        false
    }

    fn set_enabled(&mut self, _cfg: &mut AppConfig, _enabled: bool) {}

    fn execute(&mut self, _cfg: &mut AppConfig) {}

    fn has_settings_ui(&self) -> bool {
        false
    }

    /// Renders feature-specific settings inside `egui`. Returns `true` if `cfg` was mutated.
    fn render_settings_ui(&mut self, _ui: &mut egui::Ui, _cfg: &mut AppConfig) -> bool {
        false
    }

    /// Called once per frame while the local player is alive in a raid.
    fn on_tick(&mut self, _local_player: usize, _cfg: &AppConfig) {}

    /// Called automatically when leaving a raid or transitioning between maps.
    fn on_raid_exit(&mut self) {}
}

pub struct FeatureRegistry {
    features: Vec<Box<dyn Feature>>,
    was_in_game: bool,
    last_game_world: usize,
}

impl FeatureRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            features: Vec::new(),
            was_in_game: false,
            last_game_world: 0,
        };
        player::register_all(&mut reg);
        combat::register_all(&mut reg);
        visuals::register_all(&mut reg);
        reg
    }

    pub fn register(&mut self, feature: Box<dyn Feature>) {
        self.features.push(feature);
    }

    pub fn features_mut(&mut self) -> &mut [Box<dyn Feature>] {
        &mut self.features
    }

    pub fn tick(&mut self) {
        // 1. Handle edge-triggered feature hotkeys when menu is closed
        let triggered = keybinds::poll_triggered_hotkeys(state::is_menu_open());
        if !triggered.is_empty() {
            config::write(|cfg| {
                for feat_id in &triggered {
                    if let Some(feat) = self.features.iter_mut().find(|f| f.id() == feat_id) {
                        if feat.is_action() {
                            feat.execute(cfg);
                        } else if !feat.is_always_active() {
                            let next = !feat.is_enabled(cfg);
                            feat.set_enabled(cfg, next);
                        }
                    }
                }
            });
        }

        // 2. Check raid state & map transitions
        let Some(gw) = world::game_world() else {
            if self.was_in_game {
                for feat in &mut self.features {
                    feat.on_raid_exit();
                }
                self.was_in_game = false;
                self.last_game_world = 0;
            }
            return;
        };

        if gw != self.last_game_world {
            if self.last_game_world != 0 {
                for feat in &mut self.features {
                    feat.on_raid_exit();
                }
            }
            self.last_game_world = gw;
        }
        self.was_in_game = true;

        if !world::is_alive() {
            return;
        }

        let Some(local_player) = world::local_player() else {
            return;
        };

        let snap = config::snapshot();
        for feat in &mut self.features {
            feat.on_tick(local_player, &snap);
        }
    }
}

pub static REGISTRY: Lazy<Mutex<FeatureRegistry>> =
    Lazy::new(|| Mutex::new(FeatureRegistry::new()));

