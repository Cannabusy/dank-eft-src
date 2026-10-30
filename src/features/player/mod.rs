pub mod actions;
pub mod godmode;
pub mod gravity;
pub mod movement;
pub mod offline_raid;
pub mod slomo;
pub mod stamina;
pub mod third_person;
pub mod utilities;

use crate::features::FeatureRegistry;

pub fn register_all(reg: &mut FeatureRegistry) {
    // Core & Startup
    reg.register(Box::new(offline_raid::OfflineRaidFeature));
    reg.register(Box::new(offline_raid::SkipProfileSelectFeature));

    // Health & Survival
    reg.register(Box::new(godmode::GodmodeFeature::default()));
    reg.register(Box::new(stamina::InfiniteStaminaFeature));
    reg.register(Box::new(stamina::NoFoodWaterDrainFeature));

    // Movement & Flight
    reg.register(Box::new(movement::MovementSpeedFeature::default()));
    reg.register(Box::new(movement::FlyModeFeature::default()));
    reg.register(Box::new(movement::PhaseModeFeature));

    // Camera & View
    reg.register(Box::new(third_person::ThirdPersonFeature));

    // Time & Gravity
    reg.register(Box::new(slomo::SlomoFeature::default()));
    reg.register(Box::new(gravity::GravityEditorFeature::default()));

    // Raid Utilities
    reg.register(Box::new(utilities::AiIgnoreFeature));
    reg.register(Box::new(utilities::InstantSearchFeature));
    reg.register(Box::new(utilities::LuckySearchFeature));
    reg.register(Box::new(utilities::BreachDoorFeature));
    reg.register(Box::new(utilities::GymSucceedFeature));
    reg.register(Box::new(utilities::ShiftClickDeleteFeature));
    reg.register(Box::new(utilities::StreamerModeFeature));

    // Instant Actions
    reg.register(Box::new(actions::MassEliminationFeature));
    reg.register(Box::new(actions::TeleportAllAiFeature));
}
