#[repr(i32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum EBodyPartColliderType {
    None = -1,
    HeadCommon = 0,
    RibcageUp = 1,
    Pelvis = 3,
    LeftUpperArm = 4,
    LeftForearm = 5,
    RightUpperArm = 6,
    RightForearm = 7,
    LeftThigh = 8,
    LeftCalf = 9,
    RightThigh = 10,
    RightCalf = 11,
    ParietalHead = 12,
    BackHead = 13,
    Ears = 14,
    Eyes = 15,
    Jaw = 16,
    NeckFront = 17,
    NeckBack = 18,
}

#[repr(i32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ECursorResult {
    Ignore = 0,
    LockCursor = 1,
    ShowCursor = 2,
}

pub mod wild_spawn_type {
    pub const MARKSMAN: i32 = 0;
    pub const ASSAULT: i32 = 1;
    pub const BOSS_TEST: i32 = 2;
    pub const BOSS_BULLY: i32 = 3;
    pub const FOLLOWER_TEST: i32 = 4;
    pub const FOLLOWER_BULLY: i32 = 5;
    pub const BOSS_KILLA: i32 = 6;
    pub const BOSS_KOJANIY: i32 = 7;
    pub const FOLLOWER_KOJANIY: i32 = 8;
    pub const PMC_BOT: i32 = 9;
    pub const CURSED_ASSAULT: i32 = 10;
    pub const BOSS_GLUHAR: i32 = 11;
    pub const FOLLOWER_GLUHAR_ASSAULT: i32 = 12;
    pub const FOLLOWER_GLUHAR_SECURITY: i32 = 13;
    pub const FOLLOWER_GLUHAR_SCOUT: i32 = 14;
    pub const FOLLOWER_GLUHAR_SNIPE: i32 = 15;
    pub const FOLLOWER_SANITAR: i32 = 16;
    pub const BOSS_SANITAR: i32 = 17;
    pub const TEST: i32 = 18;
    pub const ASSAULT_GROUP: i32 = 19;
    pub const SECTANT_WARRIOR: i32 = 20;
    pub const SECTANT_PRIEST: i32 = 21;
    pub const BOSS_TAGILLA: i32 = 22;
    pub const FOLLOWER_TAGILLA: i32 = 23;
    pub const EX_USEC: i32 = 24;
    pub const GIFTER: i32 = 25;
    pub const BOSS_KNIGHT: i32 = 26;
    pub const FOLLOWER_BIG_PIPE: i32 = 27;
    pub const FOLLOWER_BIRD_EYE: i32 = 28;
    pub const BOSS_ZRYACHIY: i32 = 29;
    pub const FOLLOWER_ZRYACHIY: i32 = 30;
    pub const BOSS_BOAR: i32 = 32;
    pub const FOLLOWER_BOAR: i32 = 33;
    pub const ARENA_FIGHTER: i32 = 34;
    pub const ARENA_FIGHTER_EVENT: i32 = 35;
    pub const BOSS_BOAR_SNIPER: i32 = 36;
    pub const CRAZY_ASSAULT_EVENT: i32 = 37;
    pub const PEACEFULL_ZRYACHIY_EVENT: i32 = 38;
    pub const SECTACT_PRIEST_EVENT: i32 = 39;
    pub const RAVANGE_ZRYACHIY_EVENT: i32 = 40;
    pub const FOLLOWER_BOAR_CLOSE1: i32 = 41;
    pub const FOLLOWER_BOAR_CLOSE2: i32 = 42;
    pub const BOSS_KOLONTAY: i32 = 43;
    pub const FOLLOWER_KOLONTAY_ASSAULT: i32 = 44;
    pub const FOLLOWER_KOLONTAY_SECURITY: i32 = 45;
    pub const SHOOTER_BTR: i32 = 46;
    pub const BOSS_PARTISAN: i32 = 47;
    pub const SPIRIT_WINTER: i32 = 48;
    pub const SPIRIT_SPRING: i32 = 49;
    pub const PEACEMAKER: i32 = 50;
    pub const PMC_BEAR: i32 = 51;
    pub const PMC_USEC: i32 = 52;
    pub const SKIER: i32 = 53;
    pub const SECTANT_PREDVESTNIK: i32 = 57;
    pub const SECTANT_PRIZRAK: i32 = 58;
    pub const SECTANT_ONI: i32 = 59;
    pub const INFECTED_ASSAULT: i32 = 60;
    pub const INFECTED_PMC: i32 = 61;
    pub const INFECTED_CIVIL: i32 = 62;
    pub const INFECTED_LABORANT: i32 = 63;
    pub const INFECTED_TAGILLA: i32 = 64;
    pub const BOSS_TAGILLA_AGRO: i32 = 65;
    pub const BOSS_KILLA_AGRO: i32 = 66;
    pub const TAGILLA_HELPER_AGRO: i32 = 67;
    pub const BLACK_DIVISION: i32 = 68;
    pub const VS_RF: i32 = 69;
    pub const VS_RF_SNIPER: i32 = 70;
    pub const ASSAULT_TUTORIAL: i32 = 71;
    pub const SENTRY: i32 = 72;
    pub const VS_RF_FIGHT: i32 = 73;
    pub const CIVILIAN: i32 = 74;

    pub fn is_pmc(role: i32) -> bool {
        matches!(role, PMC_BEAR | PMC_USEC | 50)
    }

    pub fn is_scav(role: i32) -> bool {
        matches!(
            role,
            ASSAULT
                | MARKSMAN
                | CURSED_ASSAULT
                | ASSAULT_GROUP
                | CRAZY_ASSAULT_EVENT
                | ASSAULT_TUTORIAL
        )
    }

    pub fn is_sniper_scav(role: i32) -> bool {
        role == MARKSMAN
    }

    pub fn is_raider(role: i32) -> bool {
        role == PMC_BOT
    }

    pub fn is_rogue(role: i32) -> bool {
        role == EX_USEC
    }

    pub fn is_cultist(role: i32) -> bool {
        matches!(
            role,
            SECTANT_WARRIOR
                | SECTANT_PRIEST
                | SECTACT_PRIEST_EVENT
                | SECTANT_PREDVESTNIK
                | SECTANT_PRIZRAK
                | SECTANT_ONI
                | INFECTED_ASSAULT
                | INFECTED_PMC
                | INFECTED_CIVIL
                | INFECTED_LABORANT
                | INFECTED_TAGILLA
        )
    }

    pub fn is_pmc_or_raider(role: i32) -> bool {
        matches!(
            role,
            50 | PMC_BEAR | PMC_USEC | PMC_BOT | EX_USEC | BLACK_DIVISION
        )
    }

    pub fn is_boss(role: i32) -> bool {
        matches!(
            role,
            BOSS_TEST
                | BOSS_BULLY
                | BOSS_KILLA
                | BOSS_KOJANIY
                | BOSS_GLUHAR
                | BOSS_SANITAR
                | BOSS_TAGILLA
                | GIFTER
                | BOSS_KNIGHT
                | FOLLOWER_BIG_PIPE
                | FOLLOWER_BIRD_EYE
                | BOSS_ZRYACHIY
                | BOSS_BOAR
                | 42
                | BOSS_KOLONTAY
                | 46
                | BOSS_PARTISAN
                | BOSS_TAGILLA_AGRO
                | BOSS_KILLA_AGRO
        )
    }

    pub fn is_boss_guard(role: i32) -> bool {
        matches!(
            role,
            FOLLOWER_TEST
                | FOLLOWER_BULLY
                | FOLLOWER_KOJANIY
                | FOLLOWER_GLUHAR_ASSAULT
                | FOLLOWER_GLUHAR_SECURITY
                | FOLLOWER_GLUHAR_SCOUT
                | FOLLOWER_GLUHAR_SNIPE
                | FOLLOWER_SANITAR
                | FOLLOWER_TAGILLA
                | FOLLOWER_ZRYACHIY
                | FOLLOWER_BOAR
                | BOSS_BOAR_SNIPER
                | FOLLOWER_BOAR_CLOSE1
                | FOLLOWER_BOAR_CLOSE2
                | FOLLOWER_KOLONTAY_ASSAULT
                | FOLLOWER_KOLONTAY_SECURITY
                | TAGILLA_HELPER_AGRO
        )
    }

    pub fn role_name(role: i32) -> &'static str {
        match role {
            MARKSMAN => "Sniper Scav",
            ASSAULT | CURSED_ASSAULT | ASSAULT_GROUP => "Scav",
            BOSS_TEST => "Test Boss",
            BOSS_BULLY => "Reshala",
            FOLLOWER_TEST => "Test Guard",
            FOLLOWER_BULLY => "Reshala Guard",
            BOSS_KILLA => "Killa",
            BOSS_KOJANIY => "Shturman",
            FOLLOWER_KOJANIY => "Shturman Guard",
            PMC_BOT => "Raider",
            BOSS_GLUHAR => "Glukhar",
            FOLLOWER_GLUHAR_ASSAULT => "Glukhar Guard (Assault)",
            FOLLOWER_GLUHAR_SECURITY => "Glukhar Guard (Security)",
            FOLLOWER_GLUHAR_SCOUT => "Glukhar Guard (Scout)",
            FOLLOWER_GLUHAR_SNIPE => "Glukhar Guard (Sniper)",
            FOLLOWER_SANITAR => "Sanitar Guard",
            BOSS_SANITAR => "Sanitar",
            SECTANT_WARRIOR | SECTANT_PREDVESTNIK | SECTANT_PRIZRAK | SECTANT_ONI => "Cultist",
            SECTANT_PRIEST => "Cultist Priest",
            BOSS_TAGILLA => "Tagilla",
            FOLLOWER_TAGILLA => "Tagilla Guard",
            EX_USEC => "Rogue",
            GIFTER => "Santa",
            BOSS_KNIGHT => "Knight",
            FOLLOWER_BIG_PIPE => "Big Pipe",
            FOLLOWER_BIRD_EYE => "Birdeye",
            BOSS_ZRYACHIY => "Zryachiy",
            FOLLOWER_ZRYACHIY => "Zryachiy Guard",
            BOSS_BOAR => "Kaban",
            FOLLOWER_BOAR | FOLLOWER_BOAR_CLOSE1 | FOLLOWER_BOAR_CLOSE2 => "Kaban Guard",
            ARENA_FIGHTER | ARENA_FIGHTER_EVENT => "Arena Fighter",
            BOSS_BOAR_SNIPER => "Kaban Sniper",
            CRAZY_ASSAULT_EVENT => "Crazy Scav",
            BOSS_KOLONTAY => "Kollontay",
            FOLLOWER_KOLONTAY_ASSAULT | FOLLOWER_KOLONTAY_SECURITY => "Kollontay Guard",
            SHOOTER_BTR => "BTR Driver",
            BOSS_PARTISAN => "Partisan",
            PMC_BEAR => "BEAR",
            PMC_USEC => "USEC",
            INFECTED_ASSAULT | INFECTED_PMC | INFECTED_CIVIL | INFECTED_LABORANT => "Zombie",
            INFECTED_TAGILLA => "Infected Tagilla",
            BOSS_TAGILLA_AGRO => "Shadow of Tagilla",
            BOSS_KILLA_AGRO => "Vengeful Killa",
            TAGILLA_HELPER_AGRO => "Shadow Guard",
            BLACK_DIVISION => "Black Division",
            VS_RF | VS_RF_FIGHT => "RUAF",
            VS_RF_SNIPER => "RUAF Sniper",
            ASSAULT_TUTORIAL => "Tutorial Scav",
            SENTRY => "Sentry",
            CIVILIAN => "Civilian",
            _ => "Player",
        }
    }
}

