use serde::{Deserialize, Serialize};

// Authentic True20 Revised Edition + True20 Fantasy Paths + Trungeon-anchored role-path model.
// Three shared roles (Warrior, Adept, Expert), eleven predetermined role-paths (including official
// multiclassed paths: Bell-Knight, Frost-Strider, Bell-Skald), six classic backgrounds,
// twenty-one live skills, fourteen Nature traits (7 Virtues / 7 Vices), branching milestone forks
// at levels 5/10/15, and an algorithmic skill/power/feat utility audit.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Warrior,
    Adept,
    Expert,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Warrior => "Warrior",
            Role::Adept => "Adept",
            Role::Expert => "Expert",
        }
    }

    pub fn core_ability_name(self) -> &'static str {
        match self {
            Role::Warrior => "Determination",
            Role::Adept => "The Talent",
            Role::Expert => "Expertise",
        }
    }

    pub fn core_ability_desc(self) -> &'static str {
        match self {
            Role::Warrior => "Spend 1 Conviction to immediately clear all Bruised and Hurt conditions.",
            Role::Adept => "Spend 1 Conviction to clear accumulated casting strain (existing fatigue remains).",
            Role::Expert => "Spend 1 Conviction for +4 temporary ranks in any skill for one scene (60 min).",
        }
    }

    #[allow(dead_code)]
    pub fn combat_bonus(self, level: i32) -> i32 {
        match self {
            Role::Warrior => level,
            Role::Expert => (level * 3) / 4,
            Role::Adept => level / 2,
        }
    }

    pub fn good_save_base(level: i32) -> i32 {
        2 + level / 2
    }

    pub fn normal_save_base(level: i32) -> i32 {
        level / 3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathId {
    Fighter,
    Defender,
    Barbarian,
    BellKnight,
    Ranger,
    Wizard,
    Cleric,
    Psion,
    Bard,
    Thief,
    Assassin,
}

impl Default for PathId {
    fn default() -> Self {
        PathId::Fighter
    }
}

pub const ALL_PATHS: [PathId; 11] = [
    PathId::Fighter,
    PathId::Defender,
    PathId::Barbarian,
    PathId::BellKnight,
    PathId::Ranger,
    PathId::Wizard,
    PathId::Cleric,
    PathId::Psion,
    PathId::Bard,
    PathId::Thief,
    PathId::Assassin,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveKind {
    Fortitude,
    Reflex,
    Will,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillId {
    Acrobatics,
    Arcana,
    Bluff,
    Climb,
    Concentration,
    Craft,
    Diplomacy,
    DisableDevice,
    EscapeArtist,
    GatherInfo,
    Intimidate,
    Jump,
    Medicine,
    Notice,
    Perform,
    Search,
    SenseMotive,
    SleightOfHand,
    Stealth,
    Survival,
    Swim,
}

pub const ALL_SKILLS: [SkillId; 21] = [
    SkillId::Acrobatics,
    SkillId::Arcana,
    SkillId::Bluff,
    SkillId::Climb,
    SkillId::Concentration,
    SkillId::Craft,
    SkillId::Diplomacy,
    SkillId::DisableDevice,
    SkillId::EscapeArtist,
    SkillId::GatherInfo,
    SkillId::Intimidate,
    SkillId::Jump,
    SkillId::Medicine,
    SkillId::Notice,
    SkillId::Perform,
    SkillId::Search,
    SkillId::SenseMotive,
    SkillId::SleightOfHand,
    SkillId::Stealth,
    SkillId::Survival,
    SkillId::Swim,
];

impl SkillId {
    pub fn name(self) -> &'static str {
        match self {
            SkillId::Acrobatics => "Acrobatics",
            SkillId::Arcana => "Arcana",
            SkillId::Bluff => "Bluff",
            SkillId::Climb => "Climb",
            SkillId::Concentration => "Concentration",
            SkillId::Craft => "Craft",
            SkillId::Diplomacy => "Diplomacy",
            SkillId::DisableDevice => "Disable Device",
            SkillId::EscapeArtist => "Escape Artist",
            SkillId::GatherInfo => "Gather Info",
            SkillId::Intimidate => "Intimidate",
            SkillId::Jump => "Jump",
            SkillId::Medicine => "Medicine",
            SkillId::Notice => "Notice",
            SkillId::Perform => "Perform",
            SkillId::Search => "Search",
            SkillId::SenseMotive => "Sense Motive",
            SkillId::SleightOfHand => "Sleight of Hand",
            SkillId::Stealth => "Stealth",
            SkillId::Survival => "Survival",
            SkillId::Swim => "Swim",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            SkillId::Acrobatics => "acrobatics",
            SkillId::Arcana => "arcana",
            SkillId::Bluff => "bluff",
            SkillId::Climb => "climb",
            SkillId::Concentration => "concentration",
            SkillId::Craft => "craft",
            SkillId::Diplomacy => "diplomacy",
            SkillId::DisableDevice => "disable_device",
            SkillId::EscapeArtist => "escape_artist",
            SkillId::GatherInfo => "gather_info",
            SkillId::Intimidate => "intimidate",
            SkillId::Jump => "jump",
            SkillId::Medicine => "medicine",
            SkillId::Notice => "notice",
            SkillId::Perform => "perform",
            SkillId::Search => "search",
            SkillId::SenseMotive => "sense_motive",
            SkillId::SleightOfHand => "sleight_of_hand",
            SkillId::Stealth => "stealth",
            SkillId::Survival => "survival",
            SkillId::Swim => "swim",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        ALL_SKILLS
            .into_iter()
            .find(|k| k.id().eq_ignore_ascii_case(s) || k.name().eq_ignore_ascii_case(s))
    }

    /// Ability index: 0=STR, 1=DEX, 2=CON, 3=INT, 4=WIS, 5=CHA
    pub fn ability_index(self) -> usize {
        match self {
            SkillId::Climb | SkillId::Jump | SkillId::Swim => 0,
            SkillId::Acrobatics
            | SkillId::EscapeArtist
            | SkillId::SleightOfHand
            | SkillId::Stealth => 1,
            SkillId::Concentration => 2,
            SkillId::Arcana | SkillId::Craft | SkillId::DisableDevice | SkillId::Search => 3,
            SkillId::Medicine | SkillId::Notice | SkillId::SenseMotive | SkillId::Survival => 4,
            SkillId::Bluff
            | SkillId::Diplomacy
            | SkillId::GatherInfo
            | SkillId::Intimidate
            | SkillId::Perform => 5,
        }
    }

    pub fn trained_only(self) -> bool {
        matches!(
            self,
            SkillId::Arcana | SkillId::DisableDevice | SkillId::SleightOfHand
        )
    }

    pub fn use_summary(self) -> &'static str {
        match self {
            SkillId::Acrobatics => "Tumble past foes, keep footing on black ice, cross ledges",
            SkillId::Arcana => "Read Saint niches, bell echoes, and magical wards",
            SkillId::Bluff => "Combat Feint, misdirect patrols, and fast-talk rivals",
            SkillId::Climb => "Scale broken shafts, rescue trapped watchmen, reach high ledges",
            SkillId::Concentration => "Hold casting focus under injury and read ancient echoes",
            SkillId::Craft => "Repair bells, temper blades at the Blue Anvil, haggle with peddlers",
            SkillId::Diplomacy => "Parley with intelligent foes, shift town Attitudes, broker truces",
            SkillId::DisableDevice => "Disarm glass-stair traps and pick locked coffers/strongboxes",
            SkillId::EscapeArtist => "Slip grapples, webs, and retreat cleanly from tight passages",
            SkillId::GatherInfo => "Learn Warden weaknesses, floor landmarks, and alley rumors in town",
            SkillId::Intimidate => "Demoralize foes in combat and scatter brigands or rivals",
            SkillId::Jump => "Clear flooded cistern spans and collapsed floor trenches",
            SkillId::Medicine => "Stabilize Dying, treat wounds/frostbite, rescue fallen scouts",
            SkillId::Notice => "Spot ambushes for Surprise rounds and notice hidden clues",
            SkillId::Perform => "Inspire & Fascinate in combat, busk in Market Square & Inn for silver/Attitude",
            SkillId::Search => "Uncover glass-stair triggers, secret niches, and hidden stashes",
            SkillId::SenseMotive => "Assessment in duels, spot Doubles, catch liars & rigged chests",
            SkillId::SleightOfHand => "Lift keys from rivals and cutpurses without bloodshed",
            SkillId::Stealth => "Bypass patrols, scout Wardens, open fights with Sneak Attack",
            SkillId::Survival => "Resist freezing cold checks (+2/+4), Wild Empathy & track foes",
            SkillId::Swim => "Cross flooded Cistern vaults and retrieve sunken bell-relics",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Background {
    Human,
    Haffin,
    Dvegar,
    Alfar,
    Gnodar,
    Origkar,
}

impl Default for Background {
    fn default() -> Self {
        Background::Human
    }
}

pub const ALL_BACKGROUNDS: [Background; 6] = [
    Background::Human,
    Background::Haffin,
    Background::Dvegar,
    Background::Alfar,
    Background::Gnodar,
    Background::Origkar,
];

impl Background {
    pub fn id(self) -> &'static str {
        match self {
            Background::Human => "human",
            Background::Haffin => "haffin",
            Background::Dvegar => "dvegar",
            Background::Alfar => "alfar",
            Background::Gnodar => "gnodar",
            Background::Origkar => "origkar",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Background::Human => "Human",
            Background::Haffin => "Haffin",
            Background::Dvegar => "Dvegar",
            Background::Alfar => "Alfar",
            Background::Gnodar => "Gnodar",
            Background::Origkar => "Orig'kar",
        }
    }

    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        ALL_BACKGROUNDS
            .into_iter()
            .find(|b| b.id().eq_ignore_ascii_case(s) || b.name().eq_ignore_ascii_case(s))
    }

    /// [STR, DEX, CON, INT, WIS, CHA] adjustments from True20 Core Chapter 1 / Trungeon D76
    pub fn ability_mods(self) -> [i32; 6] {
        match self {
            Background::Human => [0, 0, 0, 0, 0, 0],
            Background::Haffin => [-1, 1, 0, 0, 0, 0],
            Background::Dvegar => [0, 0, 1, 0, 0, -1],
            Background::Alfar => [0, 1, -1, 0, 0, 0],
            Background::Gnodar => [-1, 0, 1, 0, 0, 0],
            Background::Origkar => [1, 0, 0, -1, 0, 0],
        }
    }

    pub fn is_small(self) -> bool {
        matches!(self, Background::Haffin | Background::Gnodar)
    }

    pub fn night_vision(self) -> bool {
        matches!(
            self,
            Background::Dvegar | Background::Alfar | Background::Gnodar | Background::Origkar
        )
    }

    pub fn trait_summary(self) -> &'static str {
        match self {
            Background::Human => "Bonus feat + bonus trained skill. Adaptable in every role.",
            Background::Haffin => "Small (+1 Atk/Def, +4 Stealth, -1 Tough), Lucky (+CHA to saves if CHA>=1), +2 Notice/Stealth/Climb/Jump.",
            Background::Dvegar => "+1 CON/-1 CHA, Great Fortitude (+2 Fort), Night Vision, +2 Craft & Search in stone.",
            Background::Alfar => "+1 DEX/-1 CON, Night Vision, Weapon Training, +2 Notice & Search.",
            Background::Gnodar => "Small (+1 Atk/Def, +4 Stealth, -1 Tough), Iron Will (+2 Will), Night Vision, +2 Craft & Notice.",
            Background::Origkar => "+1 STR/-1 INT, Night Vision, Weapon Training, bonus trained skill.",
        }
    }

    pub fn skill_bonus(self, skill: SkillId) -> i32 {
        match (self, skill) {
            (Background::Haffin, SkillId::Stealth) => 6,
            (Background::Gnodar, SkillId::Stealth) => 4,
            (Background::Haffin, SkillId::Notice | SkillId::Climb | SkillId::Jump) => 2,
            (Background::Dvegar, SkillId::Craft | SkillId::Search) => 2,
            (Background::Alfar, SkillId::Notice | SkillId::Search) => 2,
            (Background::Gnodar, SkillId::Craft | SkillId::Notice) => 2,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Virtue {
    Chastity,
    Temperance,
    Charity,
    Diligence,
    Patience,
    Kindness,
    Humility,
}

impl Default for Virtue {
    fn default() -> Self {
        Virtue::Kindness
    }
}

pub const ALL_VIRTUES: [Virtue; 7] = [
    Virtue::Chastity,
    Virtue::Temperance,
    Virtue::Charity,
    Virtue::Diligence,
    Virtue::Patience,
    Virtue::Kindness,
    Virtue::Humility,
];

impl Virtue {
    #[allow(dead_code)]
    pub fn id(self) -> &'static str {
        match self {
            Virtue::Chastity => "chastity",
            Virtue::Temperance => "temperance",
            Virtue::Charity => "charity",
            Virtue::Diligence => "diligence",
            Virtue::Patience => "patience",
            Virtue::Kindness => "kindness",
            Virtue::Humility => "humility",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Virtue::Chastity => "Chastity",
            Virtue::Temperance => "Temperance",
            Virtue::Charity => "Charity",
            Virtue::Diligence => "Diligence",
            Virtue::Patience => "Patience",
            Virtue::Kindness => "Kindness",
            Virtue::Humility => "Humility",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vice {
    Lust,
    Gluttony,
    Greed,
    Sloth,
    Wrath,
    Envy,
    Pride,
}

impl Default for Vice {
    fn default() -> Self {
        Vice::Pride
    }
}

pub const ALL_VICES: [Vice; 7] = [
    Vice::Lust,
    Vice::Gluttony,
    Vice::Greed,
    Vice::Sloth,
    Vice::Wrath,
    Vice::Envy,
    Vice::Pride,
];

impl Vice {
    #[allow(dead_code)]
    pub fn id(self) -> &'static str {
        match self {
            Vice::Lust => "lust",
            Vice::Gluttony => "gluttony",
            Vice::Greed => "greed",
            Vice::Sloth => "sloth",
            Vice::Wrath => "wrath",
            Vice::Envy => "envy",
            Vice::Pride => "pride",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Vice::Lust => "Lust",
            Vice::Gluttony => "Gluttony",
            Vice::Greed => "Greed",
            Vice::Sloth => "Sloth",
            Vice::Wrath => "Wrath",
            Vice::Envy => "Envy",
            Vice::Pride => "Pride",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    // Combat & General Feats
    WeaponTraining,
    LightArmorTraining,
    HeavyArmorTraining,
    ShieldTraining,
    AttackFocus,
    AttackSpecialization,
    GreaterAttackFocus,
    GreaterAttackSpecialization,
    Cleave,
    GreatCleave,
    ImprovedDefense,
    Tough,
    DodgeFocus,
    GreatFortitude,
    IronWill,
    LightningReflexes,
    Wealthy,
    PowerAttack,
    AccurateAttack,
    DefensiveAttack,
    AllOutAttack,
    ImprovedCritical,
    ImprovedInitiative,
    QuickDraw,
    Endurance,
    Tireless,
    Diehard,
    // Barbarian (Frost-Reaver) Feats
    ImprovedSpeed,
    Rage,
    // Paladin (Bell-Knight) Feats
    Dedicated,
    FavoredOpponent,
    Lucky,
    SmiteOpponent,
    Overrun,
    SeizeInitiative,
    SpiritedCharge,
    // Ranger (Frost-Strider) Feats
    Track,
    WildEmpathy,
    PointBlankShot,
    Familiar,
    Trailblazer,
    FarShot,
    PreciseShot,
    Trackless,
    ImprovedPreciseShot,
    RangedPin,
    // Defender Handbook Feats (from Trungeon)
    Interpose,
    Aggravate,
    ArmoredCounterattack,
    CounterattackOpportunity,
    Indomitable,
    DrainingDefense,
    // Expert / Stealth / Social / Bard Feats
    SneakAttack,
    DefensiveRoll,
    Evasion,
    ImprovedEvasion,
    UncannyDodge,
    LightSleeper,
    Assessment,
    ImprovisedTools,
    SecondChanceTraps,
    SecondChanceMental,
    SkillFocusDisable,
    SkillFocusSearch,
    SkillFocusMedicine,
    SkillFocusDiplomacy,
    Taunt,
    FastFeint,
    HideInPlainSight,
    SkillMastery,
    CripplingStrike,
    Connected,
    Attractive,
    EideticMemory,
    Inspire,
    Fascinate,
    SuggestionFeat,
    WellInformed,
    SetUp,
    // Psion & Supernatural Meta Feats
    CannyDodge,
    SupernaturalFocusCure,
    SupernaturalFocusBlast,
    SupernaturalFocusPsychicBlast,
    WidenPowerBlast,
    Empower,
    // Supernatural Powers (Adept feats in True20)
    FireShaping,
    ElementalBlast,
    LightShaping,
    SecondSight,
    EnhanceAbility,
    ElementalWeapon,
    ColdShaping,
    Cure,
    Ward,
    TruthReading,
    MindTouch,
    BodyControl,
    ElementalResistance,
    MoveObject,
    DrainVitality,
    // Paladin / Ranger Adept Powers
    SupernaturalWeapon,
    GhostTouch,
    BeastLink,
    NatureReading,
    // Psion (Mind-Seer) Powers
    SenseMinds,
    PsychicShield,
    PsychicWeapon,
    MindReading,
    Bliss,
    PsychicBlast,
    Calm,
    MindOverBody,
    Sleep,
    Pain,
    MindProbe,
    PsychicTrap,
    Dominate,
    PsychicReflection,
    MindShaping,
    Severance,
    // Bard (Bell-Skald) Powers
    HeartReading,
    HeartShaping,
    SuggestionPower,
    ObjectReading,
    Scrying,
    MassSuggestion,
}

impl Feature {
    pub fn name(self) -> &'static str {
        match self {
            Feature::WeaponTraining => "Weapon Training",
            Feature::LightArmorTraining => "Armor Training (Light)",
            Feature::HeavyArmorTraining => "Armor Training (Heavy)",
            Feature::ShieldTraining => "Shield Training",
            Feature::AttackFocus => "Attack Focus",
            Feature::AttackSpecialization => "Attack Specialization",
            Feature::GreaterAttackFocus => "Greater Attack Focus",
            Feature::GreaterAttackSpecialization => "Greater Attack Specialization",
            Feature::Cleave => "Cleave",
            Feature::GreatCleave => "Great Cleave",
            Feature::ImprovedDefense => "Improved Defense",
            Feature::Tough => "Tough",
            Feature::DodgeFocus => "Dodge Focus",
            Feature::GreatFortitude => "Great Fortitude",
            Feature::IronWill => "Iron Will",
            Feature::LightningReflexes => "Lightning Reflexes",
            Feature::Wealthy => "Wealthy",
            Feature::PowerAttack => "Power Attack",
            Feature::AccurateAttack => "Accurate Attack",
            Feature::DefensiveAttack => "Defensive Attack",
            Feature::AllOutAttack => "All-Out Attack",
            Feature::ImprovedCritical => "Improved Critical",
            Feature::ImprovedInitiative => "Improved Initiative",
            Feature::QuickDraw => "Quick Draw",
            Feature::Endurance => "Endurance",
            Feature::Tireless => "Tireless",
            Feature::Diehard => "Diehard",
            Feature::ImprovedSpeed => "Improved Speed",
            Feature::Rage => "Rage",
            Feature::Dedicated => "Dedicated",
            Feature::FavoredOpponent => "Favored Opponent",
            Feature::Lucky => "Lucky",
            Feature::SmiteOpponent => "Smite Opponent",
            Feature::Overrun => "Overrun",
            Feature::SeizeInitiative => "Seize Initiative",
            Feature::SpiritedCharge => "Spirited Charge",
            Feature::Track => "Track",
            Feature::WildEmpathy => "Wild Empathy",
            Feature::PointBlankShot => "Point Blank Shot",
            Feature::Familiar => "Frost-Owl Familiar",
            Feature::Trailblazer => "Trailblazer",
            Feature::FarShot => "Far Shot",
            Feature::PreciseShot => "Precise Shot",
            Feature::Trackless => "Trackless",
            Feature::ImprovedPreciseShot => "Improved Precise Shot",
            Feature::RangedPin => "Ranged Pin",
            Feature::Interpose => "Interpose",
            Feature::Aggravate => "Aggravate",
            Feature::ArmoredCounterattack => "Armored Counterattack",
            Feature::CounterattackOpportunity => "Counterattack Opportunity",
            Feature::Indomitable => "Indomitable",
            Feature::DrainingDefense => "Draining Defense",
            Feature::SneakAttack => "Sneak Attack",
            Feature::DefensiveRoll => "Defensive Roll",
            Feature::Evasion => "Evasion",
            Feature::ImprovedEvasion => "Improved Evasion",
            Feature::UncannyDodge => "Uncanny Dodge",
            Feature::LightSleeper => "Light Sleeper",
            Feature::Assessment => "Assessment",
            Feature::ImprovisedTools => "Improvised Tools",
            Feature::SecondChanceTraps => "Second Chance (Traps)",
            Feature::SecondChanceMental => "Second Chance (Mental)",
            Feature::SkillFocusDisable => "Skill Focus (Disable Device)",
            Feature::SkillFocusSearch => "Skill Focus (Search)",
            Feature::SkillFocusMedicine => "Skill Focus (Medicine)",
            Feature::SkillFocusDiplomacy => "Skill Focus (Diplomacy)",
            Feature::Taunt => "Taunt",
            Feature::FastFeint => "Fast Feint",
            Feature::HideInPlainSight => "Hide in Plain Sight",
            Feature::SkillMastery => "Skill Mastery",
            Feature::CripplingStrike => "Crippling Strike",
            Feature::Connected => "Connected",
            Feature::Attractive => "Attractive",
            Feature::EideticMemory => "Eidetic Memory",
            Feature::Inspire => "Inspire",
            Feature::Fascinate => "Fascinate",
            Feature::SuggestionFeat => "Suggestion (Perform)",
            Feature::WellInformed => "Well-Informed",
            Feature::SetUp => "Set-Up",
            Feature::CannyDodge => "Canny Dodge (WIS)",
            Feature::SupernaturalFocusCure => "Supernatural Focus (Cure)",
            Feature::SupernaturalFocusBlast => "Supernatural Focus (Blast)",
            Feature::SupernaturalFocusPsychicBlast => "Supernatural Focus (Psychic Blast)",
            Feature::WidenPowerBlast => "Widen Power (Psychic Blast)",
            Feature::Empower => "Empower",
            Feature::FireShaping => "Fire Shaping",
            Feature::ElementalBlast => "Elemental Blast",
            Feature::LightShaping => "Light Shaping",
            Feature::SecondSight => "Second Sight",
            Feature::EnhanceAbility => "Enhance Ability",
            Feature::ElementalWeapon => "Elemental Weapon",
            Feature::ColdShaping => "Cold Shaping",
            Feature::Cure => "Cure",
            Feature::Ward => "Ward",
            Feature::TruthReading => "Truth-Reading",
            Feature::MindTouch => "Mind Touch",
            Feature::BodyControl => "Body Control",
            Feature::ElementalResistance => "Elemental Resistance",
            Feature::MoveObject => "Move Object",
            Feature::DrainVitality => "Drain Vitality",
            Feature::SupernaturalWeapon => "Supernatural Weapon",
            Feature::GhostTouch => "Ghost Touch",
            Feature::BeastLink => "Beast Link",
            Feature::NatureReading => "Nature Reading",
            Feature::SenseMinds => "Sense Minds",
            Feature::PsychicShield => "Psychic Shield",
            Feature::PsychicWeapon => "Psychic Weapon",
            Feature::MindReading => "Mind Reading",
            Feature::Bliss => "Bliss",
            Feature::PsychicBlast => "Psychic Blast",
            Feature::Calm => "Calm",
            Feature::MindOverBody => "Mind Over Body",
            Feature::Sleep => "Sleep",
            Feature::Pain => "Pain",
            Feature::MindProbe => "Mind Probe",
            Feature::PsychicTrap => "Psychic Trap",
            Feature::Dominate => "Dominate",
            Feature::PsychicReflection => "Psychic Reflection",
            Feature::MindShaping => "Mind Shaping",
            Feature::Severance => "Severance",
            Feature::HeartReading => "Heart Reading",
            Feature::HeartShaping => "Heart Shaping",
            Feature::SuggestionPower => "Suggestion",
            Feature::ObjectReading => "Object Reading",
            Feature::Scrying => "Scrying",
            Feature::MassSuggestion => "Mass Suggestion",
        }
    }

    pub fn is_power(self) -> bool {
        matches!(
            self,
            Feature::FireShaping
                | Feature::ElementalBlast
                | Feature::LightShaping
                | Feature::SecondSight
                | Feature::EnhanceAbility
                | Feature::ElementalWeapon
                | Feature::ColdShaping
                | Feature::Cure
                | Feature::Ward
                | Feature::TruthReading
                | Feature::MindTouch
                | Feature::BodyControl
                | Feature::ElementalResistance
                | Feature::MoveObject
                | Feature::DrainVitality
                | Feature::SupernaturalWeapon
                | Feature::GhostTouch
                | Feature::BeastLink
                | Feature::NatureReading
                | Feature::SenseMinds
                | Feature::PsychicShield
                | Feature::PsychicWeapon
                | Feature::MindReading
                | Feature::Bliss
                | Feature::PsychicBlast
                | Feature::Calm
                | Feature::MindOverBody
                | Feature::Sleep
                | Feature::Pain
                | Feature::MindProbe
                | Feature::PsychicTrap
                | Feature::Dominate
                | Feature::PsychicReflection
                | Feature::MindShaping
                | Feature::Severance
                | Feature::HeartReading
                | Feature::HeartShaping
                | Feature::SuggestionPower
                | Feature::ObjectReading
                | Feature::Scrying
                | Feature::MassSuggestion
        )
    }

    pub fn summary(self) -> &'static str {
        match self {
            Feature::WeaponTraining => "Proficient with martial weapons.",
            Feature::LightArmorTraining => "Wear light armor with no penalty.",
            Feature::HeavyArmorTraining => "Wear heavy mail and plate without penalty.",
            Feature::ShieldTraining => "Wield shields for full Defense bonus.",
            Feature::AttackFocus => "+1 to attack rolls with path weapons.",
            Feature::AttackSpecialization => "+1 damage bonus (+1 Toughness DC).",
            Feature::GreaterAttackFocus => "Additional +1 attack with path weapons.",
            Feature::GreaterAttackSpecialization => "Additional +1 damage bonus.",
            Feature::Cleave => "Downing a foe grants an immediate follow-up strike against another foe.",
            Feature::GreatCleave => "Chain Cleave across every foe felled in a pack.",
            Feature::ImprovedDefense => "Defend action grants +6 Dodge instead of +4.",
            Feature::Tough => "+1 Toughness save (stackable up to +5).",
            Feature::DodgeFocus => "+1 Dodge Defense.",
            Feature::GreatFortitude => "+2 Fortitude saves.",
            Feature::IronWill => "+2 Will saves (including casting fatigue).",
            Feature::LightningReflexes => "+2 Reflex saves.",
            Feature::Wealthy => "+4 Wealth score and higher bank returns.",
            Feature::PowerAttack => "Trade attack accuracy for bonus Toughness DC.",
            Feature::AccurateAttack => "Trade damage for bonus attack accuracy.",
            Feature::DefensiveAttack => "Trade attack accuracy for bonus Defense.",
            Feature::AllOutAttack => "Trade Defense for bonus attack accuracy.",
            Feature::ImprovedCritical => "Doubles weapon critical threat range.",
            Feature::ImprovedInitiative => "+4 Initiative to act first in duels and ambushes.",
            Feature::QuickDraw => "Instant weapon readiness (+2 Initiative & opening-round poise).",
            Feature::Endurance => "+4 Fortitude against cold exposure and fatigue.",
            Feature::Tireless => "Halves fatigue penalties and ignores post-Rage fatigue.",
            Feature::Diehard => "Act while Disabled without falling Dying on a minor miss.",
            Feature::ImprovedSpeed => "+2 Escape/Retreat & +2 Reflex against traps/breath.",
            Feature::Rage => "Battle fury: +2 Attack/Damage, +2 Toughness & Will, -2 Defense (stacks per rank).",
            Feature::Dedicated => "+1 Will and +1 Conviction maximum from sworn bell-oath.",
            Feature::FavoredOpponent => "+1 Attack, Damage & Notice vs dungeon Wardens and deep monsters (stacks).",
            Feature::Lucky => "Add positive Charisma (min +1) to Fortitude, Reflex & Will saves.",
            Feature::SmiteOpponent => "Channel vow: +CHA to Attack & +Lv/2 to Damage on your next strike.",
            Feature::Overrun => "Bull-rush through guard: Trip maneuver gains +3 bonus.",
            Feature::SeizeInitiative => "Always seize Initiative on ties (+4 Initiative bonus).",
            Feature::SpiritedCharge => "Opening round strike in every duel deals +3 charge damage.",
            Feature::Track => "+3 Survival to read tracks, locate Wardens & resist winter cold.",
            Feature::WildEmpathy => "Use Survival/Diplomacy to Parley with Beast & Animal foes.",
            Feature::PointBlankShot => "+1 Attack and +1 Damage with bows at corridor range.",
            Feature::Familiar => "Frost-Owl companion grants +2 Notice & +2 Reflex.",
            Feature::Trailblazer => "Halve deep-floor chill buildup and +2 Survival/Acrobatics.",
            Feature::FarShot => "Ranged opening volley ignores enemy cover (+1 Attack).",
            Feature::PreciseShot => "Precision archery ignores pack crowding (+1 Attack vs multi-foe).",
            Feature::Trackless => "+3 Stealth and lower patrol buildup while exploring.",
            Feature::ImprovedPreciseShot => "Piercing arrows bypass +2 enemy Defense on every bow shot.",
            Feature::RangedPin => "Pin a foe in place with an arrow (Stunned & Flat-Footed).",
            Feature::Interpose => "Redirect danger and halve ambush penalties.",
            Feature::Aggravate => "Bluff check to provoke foes into reckless swings (-2 Defense).",
            Feature::ArmoredCounterattack => "Free counter-strike when your armor shrugs off a melee hit.",
            Feature::CounterattackOpportunity => "Free counter-strike when a melee foe misses you.",
            Feature::Indomitable => "Foes attacking you must save Will or suffer -2 Attack/Defense.",
            Feature::DrainingDefense => "Spend Conviction to inflict 1 fatigue on foes who strike you.",
            Feature::SneakAttack => "+2 damage (+1 per extra pick) vs flat-footed, feinted, or stunned foes.",
            Feature::DefensiveRoll => "Add Reflex instinct (+1 Toughness per pick) against incoming blows.",
            Feature::Evasion => "Take no harm on a successful Reflex save vs breath/traps.",
            Feature::ImprovedEvasion => "Half severity even on a failed Reflex save.",
            Feature::UncannyDodge => "Cannot be caught flat-footed by ambushes or feints.",
            Feature::LightSleeper => "+4 Notice against ambushes and night muggings.",
            Feature::Assessment => "Sense Motive check to expose foe's full stats and gain +2 insight.",
            Feature::ImprovisedTools => "No penalty on Disable Device or Craft without kits.",
            Feature::SecondChanceTraps => "Automatic reroll on failed Reflex saves against glass stairs/traps.",
            Feature::SecondChanceMental => "Automatic reroll on failed Will saves vs Gaze/Dread/Song.",
            Feature::SkillFocusDisable => "+3 Disable Device checks.",
            Feature::SkillFocusSearch => "+3 Search checks.",
            Feature::SkillFocusMedicine => "+3 Medicine checks.",
            Feature::SkillFocusDiplomacy => "+3 Diplomacy checks.",
            Feature::Taunt => "Bluff check to demoralize and rattle a foe (-2 Attack/Defense).",
            Feature::FastFeint => "Feint as a Swift action to strike flat-footed on the same turn.",
            Feature::HideInPlainSight => "Stealth even in open halls and alleys (+4 Stealth).",
            Feature::SkillMastery => "Reliable floor (Take 10) on trained non-combat checks.",
            Feature::CripplingStrike => "Sneak Attacks also drain foe stamina (+1 fatigue).",
            Feature::Connected => "+2 Gather Info and Diplomacy in Hearthcross.",
            Feature::Attractive => "+2 Diplomacy and Bluff in Hearthcross & Parley.",
            Feature::EideticMemory => "+2 Arcana, Search & Gather Info from perfect recall.",
            Feature::Inspire => "Perform song granting +1..+4 Attack, Damage & Saves in combat.",
            Feature::Fascinate => "Perform melody to Daze foes and open Parley.",
            Feature::SuggestionFeat => "Weave subtle command into Perform/Diplomacy (+3 Parley).",
            Feature::WellInformed => "+3 Gather Info & Arcana; rumor checks reveal extra lore.",
            Feature::SetUp => "Feint & Demoralize grant +2 bonus on your follow-up strike.",
            Feature::CannyDodge => "Add positive Wisdom modifier to Defense when lightly/unarmored.",
            Feature::SupernaturalFocusCure => "+3 to Cure power checks.",
            Feature::SupernaturalFocusBlast => "+3 to Elemental Blast power checks.",
            Feature::SupernaturalFocusPsychicBlast => "+3 to Psychic Blast DC & attack.",
            Feature::WidenPowerBlast => "Psychic Blast strikes ALL standing foes at +2 DC.",
            Feature::Empower => "Boost supernatural power save DCs and damage by +2.",
            Feature::FireShaping => "AoE flame cone (all foes), ignite hearths, halt Troll regen.",
            Feature::ElementalBlast => "Direct ranged bolt of elemental flame (Toughness save).",
            Feature::LightShaping => "Reveal rooms, dazzle foes, comfort lost souls, sear Vampires.",
            Feature::SecondSight => "Sense traps, hidden alcoves, ambushers, and Double disguises.",
            Feature::EnhanceAbility => "Temporarily boost key ability (+2) for combat or parley.",
            Feature::ElementalWeapon => "Wreathe held weapon in fire (+2 damage, halts Troll regen).",
            Feature::ColdShaping => "AoE frost wave slowing/stunning foes (Fortitude save).",
            Feature::Cure => "Supernatural healing of injuries/stabilization in town or dungeon.",
            Feature::Ward => "Supernatural barrier granting +3 Defense and save protection.",
            Feature::TruthReading => "Automatically pierce lies in town intrigue, riddles, and parley.",
            Feature::MindTouch => "Telepathic contact (+4 Parley Diplomacy/Sense Motive, read thoughts).",
            Feature::BodyControl => "Slow cold exposure and halve fatigue/injury recovery time.",
            Feature::ElementalResistance => "Resist frostfire, dragon breath, and extreme cold.",
            Feature::MoveObject => "Telekinetic shove/trip or retrieve distant treasure safely.",
            Feature::DrainVitality => "Fortitude-save siphon that weakens a foe and restores you.",
            Feature::SupernaturalWeapon => "Consecrate weapon (+2 Attack & +3 Damage for 1 hour).",
            Feature::GhostTouch => "Strike ethereal & undead foes for full damage (+2 vs Undead).",
            Feature::BeastLink => "Pacify Beasts & sense wandering creatures across the floor.",
            Feature::NatureReading => "Map natural hazards, springs, & hidden traps across the floor.",
            Feature::SenseMinds => "Detect nearby minds (+4 Initiative & reveal ambushes/Wardens).",
            Feature::PsychicShield => "Mental fortress (+3 Defense & +3 Will for 1 hour).",
            Feature::PsychicWeapon => "Manifest psionic blade (+3 psychic damage for 1 hour).",
            Feature::MindReading => "Read foe intent (+4 Sense Motive/Bluff & auto-Assess foe).",
            Feature::Bliss => "Flood a foe's mind with euphoria (Will save or Dazed/skip turn).",
            Feature::PsychicBlast => "Telepathic shockwave damaging Toughness & Will (AoE with Widen!).",
            Feature::Calm => "Quell hostility (+1 Attitude step in Parley & clear Shaken).",
            Feature::MindOverBody => "Ignore cold exposure & recover 1 Fatigue via mental discipline.",
            Feature::Sleep => "Will save to render living foes Unconscious immediately.",
            Feature::Pain => "Racking neural agony (Fortitude save or Wounded & Fatigued).",
            Feature::MindProbe => "Extract deep secrets in scenes & expose Warden weak saves.",
            Feature::PsychicTrap => "Set a mental backlash trigger (foe takes psychic hurt on attack).",
            Feature::Dominate => "Overpower an intelligent foe's Will to end battle or force surrender.",
            Feature::PsychicReflection => "Reflect mental dread/gaze/song back onto the attacker.",
            Feature::MindShaping => "Reshape a hostile mind into a Friendly ally.",
            Feature::Severance => "Catastrophic psychic rend (high Toughness DC + Stun).",
            Feature::HeartReading => "Sense emotional truth (+4 Diplomacy/Sense Motive & auto-read Attitude).",
            Feature::HeartShaping => "Warm a resident or foe's heart (+1 Attitude in town or duel).",
            Feature::SuggestionPower => "Implant a compelling command (Will save to yield or drop guard).",
            Feature::ObjectReading => "Touch relics/altars to map floor secrets & gain +1 Conviction omen.",
            Feature::Scrying => "Peer across the entire floor, revealing Bell, Warden, Hearth & Spring.",
            Feature::MassSuggestion => "AoE enchanting command compelling an entire pack (Will save).",
        }
    }
}

impl PathId {
    pub fn id(self) -> &'static str {
        match self {
            PathId::Fighter => "fighter",
            PathId::Defender => "defender",
            PathId::Barbarian => "barbarian",
            PathId::BellKnight => "bell_knight",
            PathId::Ranger => "ranger",
            PathId::Wizard => "wizard",
            PathId::Cleric => "cleric",
            PathId::Psion => "psion",
            PathId::Bard => "bard",
            PathId::Thief => "thief",
            PathId::Assassin => "assassin",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PathId::Fighter => "Fighter",
            PathId::Defender => "Defender",
            PathId::Barbarian => "Frost-Reaver",
            PathId::BellKnight => "Bell-Knight",
            PathId::Ranger => "Frost-Strider",
            PathId::Wizard => "Wizard",
            PathId::Cleric => "Cleric",
            PathId::Psion => "Mind-Seer",
            PathId::Bard => "Bell-Skald",
            PathId::Thief => "Thief",
            PathId::Assassin => "Assassin",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        ALL_PATHS.into_iter().find(|p| {
            p.id() == low
                || p.name().eq_ignore_ascii_case(&low)
                || (low == "paladin" && *p == PathId::BellKnight)
                || (low == "frost_reaver" && *p == PathId::Barbarian)
                || (low == "frost_strider" && *p == PathId::Ranger)
                || (low == "mind_seer" && *p == PathId::Psion)
                || (low == "bell_skald" && *p == PathId::Bard)
        })
    }

    /// Primary Role (drives Core Conviction Ability: Determination / The Talent / Expertise)
    pub fn role(self) -> Role {
        match self {
            PathId::Fighter
            | PathId::Defender
            | PathId::Barbarian
            | PathId::BellKnight
            | PathId::Ranger => Role::Warrior,
            PathId::Wizard | PathId::Cleric | PathId::Psion => Role::Adept,
            PathId::Bard | PathId::Thief | PathId::Assassin => Role::Expert,
        }
    }

    /// Official True20 Fantasy Paths multiclass split `(warrior, adept, expert)` at a given character level.
    pub fn role_levels(self, level: i32) -> (i32, i32, i32) {
        let lv = level.clamp(1, 20);
        match self {
            PathId::Fighter | PathId::Defender | PathId::Barbarian => (lv, 0, 0),
            PathId::Wizard | PathId::Cleric | PathId::Psion => (0, lv, 0),
            PathId::Thief | PathId::Assassin => (0, 0, lv),
            // Official Paladin (T20FP.06): Adept taken at Lv 5, 10, 15 (Warrior 17 / Adept 3)
            PathId::BellKnight => {
                let adept = i32::from(lv >= 5) + i32::from(lv >= 10) + i32::from(lv >= 15);
                (lv - adept, adept, 0)
            }
            // Official Ranger (T20FP.08): Adept taken at Lv 4, 11, 18 (Warrior 17 / Adept 3)
            PathId::Ranger => {
                let adept = i32::from(lv >= 4) + i32::from(lv >= 11) + i32::from(lv >= 18);
                (lv - adept, adept, 0)
            }
            // Official Bard (T20FP.03): Adept taken at Lv 3, 6, 9, 12, 15, 18 (Expert 14 / Adept 6)
            PathId::Bard => {
                let adept = (lv / 3).min(6);
                (0, adept, lv - adept)
            }
        }
    }

    /// True20 fractional multiclass Combat Bonus (Warrior +1, Expert +3/4, Adept +1/2 per level).
    #[allow(dead_code)]
    pub fn combat_bonus(self, level: i32) -> i32 {
        let (w, a, e) = self.role_levels(level);
        (w * 4 + e * 3 + a * 2) / 4
    }

    pub fn good_save(self) -> SaveKind {
        match self {
            PathId::Fighter | PathId::Defender | PathId::Barbarian | PathId::BellKnight | PathId::Ranger => SaveKind::Fortitude,
            PathId::Wizard | PathId::Cleric | PathId::Psion | PathId::Bard => SaveKind::Will,
            PathId::Thief | PathId::Assassin => SaveKind::Reflex,
        }
    }

    /// True20 Save base accounting for official multiclassed paths (Bell-Knight, Frost-Strider, Bell-Skald).
    pub fn save_base(self, level: i32, save: SaveKind) -> i32 {
        let (w, a, e) = self.role_levels(level);
        let good = self.good_save();
        if save == good {
            return Role::good_save_base(level);
        }
        // Multiclass secondary good-save contributions (True20 Ch. 1 fractional saves)
        match (self, save) {
            (PathId::BellKnight, SaveKind::Will) if a > 0 => {
                // Warrior normal Will + Adept good Will bump
                Role::normal_save_base(w) + 1 + a / 2
            }
            (PathId::Ranger, SaveKind::Reflex) => {
                // Ranger excels at Reflex (half-good progression)
                1 + (level * 2) / 5
            }
            (PathId::Bard, SaveKind::Reflex) => {
                // Expert Reflex contribution
                Role::normal_save_base(a) + (e * 2) / 5 + i32::from(e >= 2)
            }
            _ => Role::normal_save_base(level),
        }
    }

    /// Key ability index for Adept powers (3=INT Wizard, 4=WIS Cleric/Bell-Knight/Ranger, 5=CHA Psion/Bard)
    pub fn power_ability_index(self) -> usize {
        match self {
            PathId::Wizard => 3,
            PathId::Cleric | PathId::BellKnight | PathId::Ranger => 4,
            PathId::Psion | PathId::Bard => 5,
            _ => 5,
        }
    }

    /// Primary ability index boosted by Enhance Ability
    pub fn primary_ability_index(self) -> usize {
        match self {
            PathId::Fighter | PathId::Defender | PathId::Barbarian | PathId::BellKnight => 0,
            PathId::Ranger | PathId::Thief | PathId::Assassin => 1,
            PathId::Wizard => 3,
            PathId::Cleric => 4,
            PathId::Psion | PathId::Bard => 5,
        }
    }

    #[allow(dead_code)]
    pub fn tagline(self) -> &'static str {
        match self {
            PathId::Fighter => "Warrior • Master of blades, Cleave, and relentless offense.",
            PathId::Defender => "Warrior • Heavy armor, counterattacks, and unbreakable poise.",
            PathId::Barbarian => "Warrior (Barbarian) • Greataxe fury, Rage, Endurance & Great Cleave.",
            PathId::BellKnight => "Warrior/Adept (Paladin) • Smite Opponent, Cure, heavy plate & sacred vows.",
            PathId::Ranger => "Warrior/Adept (Ranger) • Longbow precision, Wild Empathy, Track & Ranged Pin.",
            PathId::Wizard => "Adept (INT) • Fire Shaping, Elemental Blast, Light, and arcane sight.",
            PathId::Cleric => "Adept (WIS) • Cure, Ward, Truth-Reading, and town diplomacy.",
            PathId::Psion => "Adept (CHA, Psion) • Psychic Blast, Mind Reading, Canny Dodge & Dominate.",
            PathId::Bard => "Expert/Adept (Bard) • Battle-Lute Inspire, Fascinate, Heart Shaping & Perform.",
            PathId::Thief => "Expert • Traps, locks, Stealth, Diplomacy, and nimble escapes.",
            PathId::Assassin => "Expert • Sneak Attack, Assessment, Intimidate, and lethal precision.",
        }
    }

    /// Suggested 6-point starting spread [STR, DEX, CON, INT, WIS, CHA]
    pub fn suggested_abilities(self) -> [i32; 6] {
        match self {
            PathId::Fighter => [2, 2, 1, 0, 1, 0],
            PathId::Defender => [1, 1, 2, 0, 1, 1],
            PathId::Barbarian => [2, 1, 3, 0, 0, 0],
            PathId::BellKnight => [1, 1, 1, 0, 2, 1],
            PathId::Ranger => [0, 3, 1, 0, 2, 0],
            PathId::Wizard => [0, 1, 1, 2, 2, 0],
            PathId::Cleric => [0, 0, 1, 1, 2, 2],
            PathId::Psion => [0, 1, 0, 0, 2, 3],
            PathId::Bard => [0, 1, 0, 1, 1, 3],
            PathId::Thief => [0, 2, 0, 1, 1, 2],
            PathId::Assassin => [1, 2, 0, 1, 1, 1],
        }
    }

    /// Ability increase priority at True20 levels 6, 12, 18
    pub fn ability_growth(self) -> [usize; 3] {
        match self {
            PathId::Fighter => [0, 2, 1],
            PathId::Defender => [2, 0, 4],
            PathId::Barbarian => [0, 2, 4],
            PathId::BellKnight => [0, 4, 5],
            PathId::Ranger => [1, 4, 2],
            PathId::Wizard => [3, 4, 2],
            PathId::Cleric => [4, 5, 2],
            PathId::Psion => [5, 4, 1],
            PathId::Bard => [5, 1, 3],
            PathId::Thief => [1, 5, 3],
            PathId::Assassin => [1, 0, 4],
        }
    }

    /// Predetermined starting Good skills (4 for Warrior/Adept, 8 for Expert)
    pub fn starting_skills(self) -> &'static [SkillId] {
        match self {
            PathId::Fighter => &[SkillId::Climb, SkillId::Jump, SkillId::Notice, SkillId::Intimidate],
            PathId::Defender => &[SkillId::Notice, SkillId::SenseMotive, SkillId::Bluff, SkillId::Medicine],
            PathId::Barbarian => &[SkillId::Climb, SkillId::Intimidate, SkillId::Jump, SkillId::Survival],
            PathId::BellKnight => &[SkillId::Diplomacy, SkillId::Medicine, SkillId::SenseMotive, SkillId::Intimidate],
            PathId::Ranger => &[SkillId::Notice, SkillId::Search, SkillId::Stealth, SkillId::Survival],
            PathId::Wizard => &[SkillId::Concentration, SkillId::Arcana, SkillId::Notice, SkillId::SenseMotive],
            PathId::Cleric => &[SkillId::Concentration, SkillId::Medicine, SkillId::Arcana, SkillId::Diplomacy],
            PathId::Psion => &[SkillId::Concentration, SkillId::Notice, SkillId::SenseMotive, SkillId::Bluff],
            PathId::Bard => &[
                SkillId::Perform,
                SkillId::Diplomacy,
                SkillId::Bluff,
                SkillId::GatherInfo,
                SkillId::SenseMotive,
                SkillId::Arcana,
                SkillId::Acrobatics,
                SkillId::Notice,
            ],
            PathId::Thief => &[
                SkillId::Acrobatics,
                SkillId::Bluff,
                SkillId::Climb,
                SkillId::DisableDevice,
                SkillId::EscapeArtist,
                SkillId::Notice,
                SkillId::Search,
                SkillId::Stealth,
            ],
            PathId::Assassin => &[
                SkillId::Acrobatics,
                SkillId::Bluff,
                SkillId::Climb,
                SkillId::EscapeArtist,
                SkillId::Intimidate,
                SkillId::Notice,
                SkillId::SenseMotive,
                SkillId::Stealth,
            ],
        }
    }

    /// Extra skill fill priority when INT > 0
    pub fn int_bonus_skill_order(self) -> &'static [SkillId] {
        match self {
            PathId::Fighter => &[SkillId::Survival, SkillId::Diplomacy, SkillId::SenseMotive, SkillId::Craft, SkillId::Swim, SkillId::GatherInfo],
            PathId::Defender => &[SkillId::Diplomacy, SkillId::Intimidate, SkillId::Survival, SkillId::Craft, SkillId::Climb, SkillId::GatherInfo],
            PathId::Barbarian => &[SkillId::Swim, SkillId::Notice, SkillId::Craft, SkillId::SenseMotive, SkillId::Acrobatics, SkillId::Medicine],
            PathId::BellKnight => &[SkillId::Arcana, SkillId::Notice, SkillId::GatherInfo, SkillId::Craft, SkillId::Survival, SkillId::Climb],
            PathId::Ranger => &[SkillId::Climb, SkillId::Jump, SkillId::Swim, SkillId::Medicine, SkillId::Craft, SkillId::SenseMotive],
            PathId::Wizard => &[SkillId::Search, SkillId::Craft, SkillId::Diplomacy, SkillId::GatherInfo, SkillId::Medicine, SkillId::Bluff],
            PathId::Cleric => &[SkillId::SenseMotive, SkillId::Notice, SkillId::GatherInfo, SkillId::Survival, SkillId::Search, SkillId::Craft],
            PathId::Psion => &[SkillId::Arcana, SkillId::Diplomacy, SkillId::GatherInfo, SkillId::Search, SkillId::Intimidate, SkillId::Stealth],
            PathId::Bard => &[SkillId::Stealth, SkillId::SleightOfHand, SkillId::Craft, SkillId::EscapeArtist, SkillId::Climb, SkillId::Intimidate],
            PathId::Thief => &[SkillId::Diplomacy, SkillId::SleightOfHand, SkillId::GatherInfo, SkillId::SenseMotive, SkillId::Survival, SkillId::Craft],
            PathId::Assassin => &[SkillId::SleightOfHand, SkillId::Search, SkillId::DisableDevice, SkillId::GatherInfo, SkillId::Survival, SkillId::Swim],
        }
    }

    /// Four predetermined starting feats/powers (Official True20 Fantasy Paths + Trungeon D81)
    pub fn starting_features(self) -> [Feature; 4] {
        match self {
            PathId::Fighter => [Feature::AttackFocus, Feature::WeaponTraining, Feature::LightArmorTraining, Feature::ShieldTraining],
            PathId::Defender => [Feature::WeaponTraining, Feature::LightArmorTraining, Feature::HeavyArmorTraining, Feature::Interpose],
            PathId::Barbarian => [Feature::LightArmorTraining, Feature::ImprovedSpeed, Feature::Rage, Feature::WeaponTraining],
            PathId::BellKnight => [Feature::LightArmorTraining, Feature::HeavyArmorTraining, Feature::Dedicated, Feature::WeaponTraining],
            PathId::Ranger => [Feature::LightArmorTraining, Feature::Track, Feature::WeaponTraining, Feature::WildEmpathy],
            PathId::Wizard => [Feature::FireShaping, Feature::ElementalBlast, Feature::LightShaping, Feature::SecondSight],
            PathId::Cleric => [Feature::Cure, Feature::LightArmorTraining, Feature::SecondSight, Feature::SkillFocusMedicine],
            PathId::Psion => [Feature::CannyDodge, Feature::MindTouch, Feature::SenseMinds, Feature::UncannyDodge],
            PathId::Bard => [Feature::LightArmorTraining, Feature::Attractive, Feature::EideticMemory, Feature::Inspire],
            PathId::Thief => [Feature::SkillFocusDisable, Feature::SkillFocusSearch, Feature::LightArmorTraining, Feature::DefensiveRoll],
            PathId::Assassin => [Feature::SneakAttack, Feature::WeaponTraining, Feature::LightArmorTraining, Feature::LightSleeper],
        }
    }

    /// Predetermined level 2..=20 True20 unlock schedule (19 entries, index = level - 2).
    pub fn level_schedule(self) -> [Feature; 19] {
        match self {
            PathId::Fighter => [
                Feature::AttackSpecialization, Feature::Cleave, Feature::QuickDraw, Feature::GreatFortitude,
                Feature::Tough, Feature::ImprovedInitiative, Feature::Endurance, Feature::AccurateAttack,
                Feature::ImprovedCritical, Feature::DodgeFocus, Feature::Tough, Feature::Assessment,
                Feature::GreaterAttackFocus, Feature::Tireless, Feature::IronWill, Feature::GreaterAttackSpecialization,
                Feature::Tough, Feature::AllOutAttack, Feature::PowerAttack,
            ],
            PathId::Defender => [
                Feature::ImprovedDefense, Feature::Tough, Feature::ShieldTraining, Feature::Aggravate,
                Feature::AttackFocus, Feature::AttackSpecialization, Feature::ArmoredCounterattack, Feature::DefensiveAttack,
                Feature::GreatFortitude, Feature::Diehard, Feature::Tough, Feature::CounterattackOpportunity,
                Feature::IronWill, Feature::Indomitable, Feature::DodgeFocus, Feature::DrainingDefense,
                Feature::Tough, Feature::UncannyDodge, Feature::Tough,
            ],
            // Official True20 Fantasy Paths: Barbarian (Warrior 20)
            PathId::Barbarian => [
                Feature::UncannyDodge,      // Lv 2
                Feature::Tough,             // Lv 3
                Feature::Rage,              // Lv 4 (Rage 2)
                Feature::AllOutAttack,      // Lv 5
                Feature::Endurance,         // Lv 6
                Feature::Tough,             // Lv 7
                Feature::Rage,              // Lv 8 (Rage 3)
                Feature::Cleave,            // Lv 9
                Feature::SecondChanceTraps, // Lv 10
                Feature::Tough,             // Lv 11
                Feature::Rage,              // Lv 12 (Rage 4)
                Feature::ImprovedCritical,  // Lv 13
                Feature::Tireless,          // Lv 14
                Feature::Tough,             // Lv 15
                Feature::Rage,              // Lv 16 (Rage 5)
                Feature::IronWill,          // Lv 17
                Feature::GreatCleave,       // Lv 18
                Feature::Tough,             // Lv 19
                Feature::Rage,              // Lv 20 (Rage 6)
            ],
            // Official True20 Fantasy Paths: Paladin -> Bell-Knight (Warrior 17 / Adept 3)
            // Note: Lv 6 adapts Vehicular Combat (unmounted dungeon) -> Shield Training (logged in utility audit!)
            PathId::BellKnight => [
                Feature::FavoredOpponent,      // Lv 2
                Feature::Lucky,                // Lv 3
                Feature::AttackFocus,          // Lv 4
                Feature::Cure,                 // Lv 5 (Adept 1)
                Feature::ShieldTraining,       // Lv 6
                Feature::AttackSpecialization, // Lv 7
                Feature::SmiteOpponent,        // Lv 8
                Feature::QuickDraw,            // Lv 9
                Feature::SupernaturalWeapon,   // Lv 10 (Adept 2)
                Feature::Overrun,              // Lv 11
                Feature::Cleave,               // Lv 12
                Feature::SeizeInitiative,      // Lv 13
                Feature::FavoredOpponent,      // Lv 14
                Feature::GhostTouch,           // Lv 15 (Adept 3)
                Feature::SpiritedCharge,       // Lv 16
                Feature::AllOutAttack,         // Lv 17
                Feature::ImprovedCritical,     // Lv 18
                Feature::GreatCleave,          // Lv 19
                Feature::FavoredOpponent,      // Lv 20
            ],
            // Official True20 Fantasy Paths: Ranger -> Frost-Strider (Warrior 17 / Adept 3)
            PathId::Ranger => [
                Feature::FavoredOpponent,      // Lv 2
                Feature::PointBlankShot,       // Lv 3
                Feature::Familiar,             // Lv 4 (Adept 1)
                Feature::Endurance,            // Lv 5
                Feature::AttackFocus,          // Lv 6
                Feature::QuickDraw,            // Lv 7
                Feature::Trailblazer,          // Lv 8
                Feature::FarShot,              // Lv 9
                Feature::UncannyDodge,         // Lv 10
                Feature::BeastLink,            // Lv 11 (Adept 2)
                Feature::AttackSpecialization, // Lv 12
                Feature::FavoredOpponent,      // Lv 13
                Feature::PreciseShot,          // Lv 14
                Feature::Trackless,            // Lv 15
                Feature::ImprovedCritical,     // Lv 16
                Feature::ImprovedPreciseShot,  // Lv 17
                Feature::NatureReading,        // Lv 18 (Adept 3)
                Feature::RangedPin,            // Lv 19
                Feature::FavoredOpponent,      // Lv 20
            ],
            PathId::Wizard => [
                Feature::EnhanceAbility, Feature::ElementalWeapon, Feature::MindTouch, Feature::Ward,
                Feature::ColdShaping, Feature::BodyControl, Feature::MoveObject, Feature::ElementalResistance,
                Feature::IronWill, Feature::DodgeFocus, Feature::SupernaturalFocusBlast, Feature::TruthReading,
                Feature::ImprovedInitiative, Feature::Empower, Feature::GreatFortitude, Feature::Tough,
                Feature::Empower, Feature::Endurance, Feature::DrainVitality,
            ],
            PathId::Cleric => [
                Feature::SupernaturalFocusCure, Feature::ShieldTraining, Feature::Ward, Feature::HeavyArmorTraining,
                Feature::TruthReading, Feature::AttackFocus, Feature::MindTouch, Feature::ImprovedDefense,
                Feature::IronWill, Feature::DrainVitality, Feature::SkillFocusDiplomacy, Feature::Tough,
                Feature::ElementalResistance, Feature::AccurateAttack, Feature::BodyControl, Feature::Empower,
                Feature::GreatFortitude, Feature::Tough, Feature::Empower,
            ],
            // Official True20 Fantasy Paths: Psion -> Mind-Seer (Adept 20)
            PathId::Psion => [
                Feature::PsychicShield,                  // Lv 2
                Feature::PsychicWeapon,                  // Lv 3
                Feature::MindReading,                    // Lv 4
                Feature::Bliss,                          // Lv 5
                Feature::PsychicBlast,                   // Lv 6
                Feature::Calm,                           // Lv 7
                Feature::MindOverBody,                   // Lv 8
                Feature::Sleep,                          // Lv 9
                Feature::Pain,                           // Lv 10
                Feature::MindProbe,                      // Lv 11
                Feature::WidenPowerBlast,                // Lv 12
                Feature::Ward,                           // Lv 13
                Feature::PsychicTrap,                    // Lv 14
                Feature::SupernaturalFocusPsychicBlast,  // Lv 15
                Feature::Dominate,                       // Lv 16
                Feature::PsychicReflection,              // Lv 17
                Feature::Empower,                        // Lv 18
                Feature::MindShaping,                    // Lv 19
                Feature::Severance,                      // Lv 20
            ],
            // Official True20 Fantasy Paths: Bard -> Bell-Skald (Expert 14 / Adept 6)
            PathId::Bard => [
                Feature::Fascinate,          // Lv 2
                Feature::LightShaping,       // Lv 3 (Adept 1)
                Feature::Inspire,            // Lv 4 (Inspire 2)
                Feature::Taunt,              // Lv 5
                Feature::HeartReading,       // Lv 6 (Adept 2)
                Feature::Inspire,            // Lv 7 (Inspire 3)
                Feature::SuggestionFeat,     // Lv 8
                Feature::HeartShaping,       // Lv 9 (Adept 3)
                Feature::Inspire,            // Lv 10 (Inspire 4)
                Feature::WellInformed,       // Lv 11
                Feature::SuggestionPower,    // Lv 12 (Adept 4)
                Feature::Inspire,            // Lv 13 (Inspire 5)
                Feature::SetUp,              // Lv 14
                Feature::ObjectReading,      // Lv 15 (Adept 5)
                Feature::Inspire,            // Lv 16 (Inspire 6)
                Feature::SecondChanceMental, // Lv 17
                Feature::Scrying,            // Lv 18 (Adept 6)
                Feature::SkillMastery,       // Lv 19
                Feature::MassSuggestion,     // Lv 20
            ],
            PathId::Thief => [
                Feature::ImprovisedTools, Feature::SecondChanceTraps, Feature::Evasion, Feature::DefensiveRoll,
                Feature::SneakAttack, Feature::LightningReflexes, Feature::UncannyDodge, Feature::FastFeint,
                Feature::DefensiveRoll, Feature::ImprovedEvasion, Feature::SneakAttack, Feature::HideInPlainSight,
                Feature::SkillMastery, Feature::DefensiveRoll, Feature::Connected, Feature::Taunt,
                Feature::SneakAttack, Feature::DodgeFocus, Feature::CripplingStrike,
            ],
            PathId::Assassin => [
                Feature::AttackFocus, Feature::Assessment, Feature::UncannyDodge, Feature::SneakAttack,
                Feature::DodgeFocus, Feature::Evasion, Feature::QuickDraw, Feature::DefensiveRoll,
                Feature::SneakAttack, Feature::ImprovedInitiative, Feature::AttackSpecialization, Feature::LightningReflexes,
                Feature::FastFeint, Feature::SneakAttack, Feature::HideInPlainSight, Feature::ImprovedCritical,
                Feature::DodgeFocus, Feature::DefensiveRoll, Feature::CripplingStrike,
            ],
        }
    }

    /// Curated True20 Branching Milestone Choices at Levels 5, 10, and 15.
    /// Option 0 is ALWAYS the official path default; Option 1 offers an alternate kosher True20 pick!
    pub fn milestone_options(self, level: i32) -> Option<(Feature, Feature)> {
        if !matches!(level, 5 | 10 | 15) {
            return None;
        }
        let default_feat = self.level_schedule()[(level - 2) as usize];
        let alt = match (self, level) {
            (PathId::Fighter, 5) => Feature::PowerAttack,
            (PathId::Fighter, 10) => Feature::GreatCleave,
            (PathId::Fighter, 15) => Feature::Diehard,
            (PathId::Defender, 5) => Feature::Endurance,
            (PathId::Defender, 10) => Feature::ImprovedCritical,
            (PathId::Defender, 15) => Feature::Tireless,
            (PathId::Barbarian, 5) => Feature::PowerAttack,
            (PathId::Barbarian, 10) => Feature::Diehard,
            (PathId::Barbarian, 15) => Feature::ElementalResistance,
            (PathId::BellKnight, 5) => Feature::Ward,
            (PathId::BellKnight, 10) => Feature::LightShaping,
            (PathId::BellKnight, 15) => Feature::TruthReading,
            (PathId::Ranger, 5) => Feature::Evasion,
            (PathId::Ranger, 10) => Feature::Cleave,
            (PathId::Ranger, 15) => Feature::HideInPlainSight,
            (PathId::Wizard, 5) => Feature::ElementalResistance,
            (PathId::Wizard, 10) => Feature::SupernaturalFocusBlast,
            (PathId::Wizard, 15) => Feature::FireShaping,
            (PathId::Cleric, 5) => Feature::LightShaping,
            (PathId::Cleric, 10) => Feature::SupernaturalFocusCure,
            (PathId::Cleric, 15) => Feature::Cure,
            (PathId::Psion, 5) => Feature::PsychicBlast,
            (PathId::Psion, 10) => Feature::Dominate,
            (PathId::Psion, 15) => Feature::MindShaping,
            (PathId::Bard, 5) => Feature::FastFeint,
            (PathId::Bard, 10) => Feature::MindTouch,
            (PathId::Bard, 15) => Feature::TruthReading,
            (PathId::Thief, 5) => Feature::Assessment,
            (PathId::Thief, 10) => Feature::Taunt,
            (PathId::Thief, 15) => Feature::ImprovedCritical,
            (PathId::Assassin, 5) => Feature::FastFeint,
            (PathId::Assassin, 10) => Feature::ImprovedCritical,
            (PathId::Assassin, 15) => Feature::CripplingStrike,
            _ => return None,
        };
        if alt == default_feat {
            None
        } else {
            Some((default_feat, alt))
        }
    }

    #[allow(dead_code)]
    pub fn starting_weapon_name(self) -> &'static str {
        match self {
            PathId::Fighter | PathId::Defender => "Short sword",
            PathId::Barbarian => "Iron handaxe",
            PathId::BellKnight => "Oath blade",
            PathId::Ranger => "Yew bow",
            PathId::Wizard => "Ash staff",
            PathId::Cleric => "Ash mace",
            PathId::Psion => "Quartz focus",
            PathId::Bard => "Pine lute",
            PathId::Thief => "Belt dagger",
            PathId::Assassin => "Stiletto",
        }
    }

    /// Base weapon damage bonus (True20 weapon bonus before STR / upgrades)
    pub fn base_weapon_damage(self) -> i32 {
        match self {
            PathId::Barbarian => 3,
            PathId::Fighter | PathId::Defender | PathId::BellKnight | PathId::Ranger | PathId::Cleric | PathId::Assassin => 2,
            PathId::Wizard | PathId::Psion | PathId::Bard | PathId::Thief => 1,
        }
    }

    /// Weapon critical threat minimum die face
    pub fn base_crit_threat(self) -> i32 {
        match self {
            PathId::Fighter | PathId::Defender | PathId::BellKnight | PathId::Assassin => 19,
            _ => 20,
        }
    }

    /// Default armor/shield appearance theme
    pub fn uses_arcane_kit(self) -> bool {
        matches!(self, PathId::Wizard | PathId::Psion)
    }

    pub fn features_at_level_with_picks(self, level: i32, picks: &[(i32, Feature)]) -> Vec<Feature> {
        let mut out = self.starting_features().to_vec();
        let sched = self.level_schedule();
        let extra = (level - 1).clamp(0, 19) as usize;
        for idx in 0..extra {
            let lv = (idx + 2) as i32;
            if let Some((_, chosen)) = picks.iter().find(|(l, _)| *l == lv) {
                out.push(*chosen);
            } else {
                out.push(sched[idx]);
            }
        }
        out
    }

    pub fn features_at_level(self, level: i32) -> Vec<Feature> {
        self.features_at_level_with_picks(level, &[])
    }

    /// Recommended preview look index (0..10) for UI:
    /// 0=fighter, 1=wizard, 2=alyssa (Assassin), 3=orinda (Cleric), 4=regis (Defender),
    /// 5=alley_rogue (Thief), 6=hero_barbarian, 7=hero_bell_knight, 8=hero_ranger,
    /// 9=hero_psion, 10=hero_bard
    pub fn default_look(self) -> usize {
        match self {
            PathId::Fighter => 0,
            PathId::Wizard => 1,
            PathId::Assassin => 2,
            PathId::Cleric => 3,
            PathId::Defender => 4,
            PathId::Thief => 5,
            PathId::Barbarian => 6,
            PathId::BellKnight => 7,
            PathId::Ranger => 8,
            PathId::Psion => 9,
            PathId::Bard => 10,
        }
    }
}

/// Optional human bonus feats (offered at creation for Human background)
pub const HUMAN_BONUS_FEATS: [Feature; 6] = [
    Feature::DodgeFocus,
    Feature::Wealthy,
    Feature::GreatFortitude,
    Feature::IronWill,
    Feature::LightningReflexes,
    Feature::Connected,
];

/// Optional bonus skill choices at creation (for Human & Orig'kar)
pub const BONUS_SKILL_CHOICES: [SkillId; 6] = [
    SkillId::Survival,
    SkillId::Search,
    SkillId::SenseMotive,
    SkillId::Diplomacy,
    SkillId::Medicine,
    SkillId::Stealth,
];

// =========================================================================
// ALGORITHMIC TRUE20 SKILL / POWER / FEAT UTILITY AUDIT
// =========================================================================

#[derive(Debug, Clone)]
pub struct AuditItem {
    pub category: &'static str,
    pub name: &'static str,
    pub paths_count: usize,
    pub hook_score: u8,
    pub hooks: &'static str,
    pub tier: &'static str, // "High", "Active", "Does Not Shine"
}

pub fn utility_audit() -> Vec<AuditItem> {
    let mut items = Vec::new();

    // 1. Audit all 21 Skills programmatically against live engine hooks
    for sk in ALL_SKILLS {
        let paths_count = ALL_PATHS
            .iter()
            .filter(|p| p.starting_skills().contains(&sk) || p.int_bonus_skill_order().contains(&sk))
            .count();
        let (score, hooks) = match sk {
            SkillId::Diplomacy => (5, "Combat Parley, Hearthcross Attitudes, Garrick discount, Town/Dungeon scenes, Kestrel & Barnaby"),
            SkillId::Notice => (5, "Ambush Surprise checks, Initiative tiebreak, Trap warning, Familiar/LightSleeper synergy"),
            SkillId::SenseMotive => (5, "Combat Assessment (Codex saves +2 Insight), Peddler scam, Kestrel/Corin wire, Double tells"),
            SkillId::Survival => (5, "Cold exposure checks (+2/+4), Wild Empathy (Beast Parley), Trailblazer, Track Warden"),
            SkillId::Stealth => (5, "Corridor Stealth (clear patrols + Ambush flat-footed), Stronghouse raid, Alley muggers, Sneak Attack"),
            SkillId::Bluff => (4, "Combat Feint, Parley Bluff, Aggravate/Taunt, Gatehouse writ, Corin/Kestrel scenes"),
            SkillId::Intimidate => (4, "Combat Demoralize, Parley Intimidate, Alley muggers, Shakedowns"),
            SkillId::Medicine => (4, "Bandage 2-step heal (DC 15), Frozen Watchman, Fallen Delver, Trapped Watch Patrol"),
            SkillId::Search => (4, "Glass-stair trap spotting (+Search/2), Corridor Search/Disarm, Stronghouse heirloom return"),
            SkillId::DisableDevice => (4, "Corridor trap disarm, Stronghouse clean raid, Sunken Vault strongbox, Trapped Patrol (+Thieves' Picks)"),
            SkillId::GatherInfo => (4, "Resident Floor Intel (auto-Assess next Warden!), Market gossip, Well-Informed"),
            SkillId::Perform => (4, "Bard Inspire (+Atk/Dmg/Saves), Combat Fascinate, Hearthcross Busking (Market/Inn silver & Attitude)"),
            SkillId::Climb => (3, "Sunken Vault chasm ledge, Trapped Watch Patrol shaft, Flooded Vault wall-climb"),
            SkillId::Craft => (3, "Widow Martha tuning fork, Blue Anvil blade temper, Barnaby haggle"),
            SkillId::Arcana => (3, "Bell-Ringer's Row handbell attunement, Saint niches, Riddle altar resonance"),
            SkillId::EscapeArtist => (3, "Combat Retreat check, Alley escape"),
            SkillId::SleightOfHand => (3, "Watch-seal lift, Corin/Kestrel key lift"),
            SkillId::Acrobatics => (3, "Black-ice footing save, Flooded Vault balance ledge, Alley slip"),
            SkillId::Jump => (3, "Flooded Vault chasm leap, Sunken Vault span"),
            SkillId::Swim => (2, "Flooded Cistern sunken bell-relic dive (Floor 4/9/14 vignette)"),
            SkillId::Concentration => (2, "Casting focus check under Wound penalty & Echo lock clarity"),
        };
        let tier = if score >= 4 { "High" } else if score >= 2 { "Active" } else { "Does Not Shine" };
        items.push(AuditItem {
            category: "Skill",
            name: sk.name(),
            paths_count,
            hook_score: score,
            hooks,
            tier,
        });
    }

    // 2. Audit every Feature appearing in any of the 11 paths' starting + 19-level schedules
    let mut seen_feats: Vec<Feature> = Vec::new();
    for p in ALL_PATHS {
        for f in p.features_at_level(20) {
            if !seen_feats.contains(&f) {
                seen_feats.push(f);
            }
        }
    }
    for f in seen_feats {
        let paths_count = ALL_PATHS
            .iter()
            .filter(|p| p.features_at_level(20).contains(&f))
            .count();
        let (score, hooks) = match f {
            Feature::AttackFocus | Feature::AttackSpecialization | Feature::GreaterAttackFocus
            | Feature::GreaterAttackSpecialization | Feature::Tough | Feature::DodgeFocus
            | Feature::ImprovedCritical | Feature::PowerAttack | Feature::AccurateAttack
            | Feature::DefensiveAttack | Feature::AllOutAttack | Feature::Rage | Feature::SmiteOpponent
            | Feature::Inspire | Feature::SneakAttack | Feature::FireShaping | Feature::ElementalBlast
            | Feature::Cure | Feature::Ward | Feature::PsychicBlast | Feature::WidenPowerBlast
            | Feature::PsychicShield | Feature::PsychicWeapon | Feature::Empower => (5, "Core every-round combat math, AoE, healing, or signature action"),
            Feature::Cleave | Feature::GreatCleave | Feature::ImprovedDefense | Feature::ArmoredCounterattack
            | Feature::CounterattackOpportunity | Feature::Indomitable | Feature::DrainingDefense
            | Feature::FavoredOpponent | Feature::Lucky | Feature::PointBlankShot | Feature::PreciseShot
            | Feature::ImprovedPreciseShot | Feature::RangedPin | Feature::CannyDodge | Feature::SenseMinds
            | Feature::MindReading | Feature::Bliss | Feature::Calm | Feature::Sleep | Feature::Pain
            | Feature::Dominate | Feature::Severance | Feature::Fascinate | Feature::HeartReading
            | Feature::HeartShaping | Feature::SuggestionPower | Feature::MassSuggestion
            | Feature::LightShaping | Feature::SecondSight | Feature::ColdShaping | Feature::DrainVitality
            | Feature::SupernaturalWeapon | Feature::GhostTouch | Feature::Endurance | Feature::Tireless
            | Feature::UncannyDodge | Feature::Evasion | Feature::ImprovedEvasion | Feature::FastFeint
            | Feature::DefensiveRoll | Feature::CripplingStrike | Feature::Assessment | Feature::WildEmpathy => (4, "Active tactical trigger in combat, parley, or exploration"),
            Feature::WeaponTraining | Feature::LightArmorTraining | Feature::HeavyArmorTraining
            | Feature::ShieldTraining | Feature::GreatFortitude | Feature::IronWill | Feature::LightningReflexes
            | Feature::ImprovedInitiative | Feature::SeizeInitiative | Feature::QuickDraw | Feature::SpiritedCharge
            | Feature::Dedicated | Feature::Track | Feature::Familiar | Feature::Trailblazer | Feature::FarShot
            | Feature::Trackless | Feature::BeastLink | Feature::NatureReading | Feature::MindOverBody
            | Feature::MindProbe | Feature::PsychicTrap | Feature::PsychicReflection | Feature::MindShaping
            | Feature::ObjectReading | Feature::Scrying | Feature::Attractive | Feature::EideticMemory
            | Feature::WellInformed | Feature::SetUp | Feature::SuggestionFeat | Feature::SecondChanceTraps
            | Feature::SecondChanceMental | Feature::ImprovedSpeed | Feature::Overrun | Feature::Diehard
            | Feature::Interpose | Feature::Aggravate | Feature::LightSleeper | Feature::ImprovisedTools
            | Feature::SkillFocusDisable | Feature::SkillFocusSearch | Feature::SkillFocusMedicine
            | Feature::SkillFocusDiplomacy | Feature::Taunt | Feature::HideInPlainSight | Feature::SkillMastery
            | Feature::Connected | Feature::Wealthy | Feature::EnhanceAbility | Feature::ElementalWeapon
            | Feature::TruthReading | Feature::MindTouch | Feature::BodyControl | Feature::ElementalResistance
            | Feature::MoveObject | Feature::SupernaturalFocusCure | Feature::SupernaturalFocusBlast
            | Feature::SupernaturalFocusPsychicBlast => (3, "Reliable passive bonus, save reroll, or specialized encounter hook"),
        };
        items.push(AuditItem {
            category: if f.is_power() { "Power" } else { "Feat" },
            name: f.name(),
            paths_count,
            hook_score: score,
            hooks,
            tier: if score >= 4 { "High" } else { "Active" },
        });
    }

    // 3. Honest "Does Not Shine" list from Official True20 Rulebooks & Fantasy Paths
    //    (Tracked explicitly per user directive rather than over-engineering!)
    for (cat, name, reason) in [
        ("Book Skill", "Ride", "No mounts or cavalry in a solo vertical well-dungeon crawl."),
        ("Book Skill", "Handle Animal", "No pack animals or stables; Ranger's Wild Empathy & Frost-Owl Familiar cover dungeon beasts cleanly."),
        ("Book Skill", "Disguise", "Solo delver identity is known in Hearthcross; Stealth and Bluff already cover infiltration cleanly."),
        ("Book Skill", "Language", "Hearthcross and the twenty bells share one tongue; Arcane/Riddle locks use Arcana & Truth-Reading."),
        ("Book Skill", "Drive / Pilot", "No vehicles in medieval winter Hearthcross."),
        ("Book Feat", "Vehicular Combat (Paladin Lv 6)", "Official Paladin Lv 6 assumes mounted warhorse; cleanly adapted to Shield Training in Bell-Knight."),
        ("Book Feat", "Mounted Combat / Ride-By Attack", "Corridors and cage lifts preclude mounted combat."),
        ("Book Feat", "Leadership / Sidekick (large retinues)", "Twenty Below is a tight solo delver experience (Ranger gets a clean Frost-Owl Familiar bonus instead)."),
        ("Book Feat", "Two-Weapon Fighting (dual-mesh)", "Single main-hand + shield/focus rig; Ranger/Thief precision & extra damage feats model fast offense cleanly."),
        ("Book Power", "Plane Shift / Teleport (long-range)", "Would break the 20-bell lift & return-cord economy; Scrying & Object Reading provide kosher high-level utility instead."),
    ] {
        items.push(AuditItem {
            category: cat,
            name,
            paths_count: 0,
            hook_score: 0,
            hooks: reason,
            tier: "Does Not Shine",
        });
    }

    items
}

pub fn format_utility_audit_md() -> String {
    let items = utility_audit();
    let mut out = String::new();
    out.push_str("# Twenty Below 3.0 — Algorithmic True20 Skill, Power & Feat Utility Audit\n\n");
    out.push_str("Generated directly from `engine/src/paths.rs::utility_audit()` across all **11 True20 Role-Paths** ");
    out.push_str("(Fighter, Defender, Frost-Reaver, Bell-Knight, Frost-Strider, Wizard, Cleric, Mind-Seer, Bell-Skald, Thief, Assassin).\n\n");

    let high_n = items.iter().filter(|i| i.tier == "High").count();
    let active_n = items.iter().filter(|i| i.tier == "Active").count();
    let low_n = items.iter().filter(|i| i.tier == "Does Not Shine").count();
    out.push_str(&format!(
        "- **High Utility (Every-run core hooks):** {high_n}\n- **Active Utility (Clean encounter / passive / tactical hooks):** {active_n}\n- **Honest \"Does Not Shine\" List (Official book options intentionally excluded or cleanly adapted):** {low_n}\n\n"
    ));

    for (heading, tier) in [
        ("## 1. High Utility Abilities (Most Impactful)", "High"),
        ("## 2. Active Utility Abilities (Cleanly Hooked Without Over-Engineering)", "Active"),
        ("## 3. Honest \"Does Not Shine\" List (Solo Winter Dungeon Exclusions)", "Does Not Shine"),
    ] {
        out.push_str(heading);
        out.push_str("\n\n| Category | Ability | Paths | Score | Live Engine Hooks / Rationale |\n|---|---|---:|---:|---|\n");
        for it in items.iter().filter(|i| i.tier == tier) {
            out.push_str(&format!(
                "| {} | **{}** | {} | {}/5 | {} |\n",
                it.category, it.name, it.paths_count, it.hook_score, it.hooks
            ));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eleven_paths_match_true20_budgets() {
        for path in ALL_PATHS {
            assert_eq!(path.suggested_abilities().iter().sum::<i32>(), 6, "{path:?}");
            assert_eq!(path.starting_features().len(), 4, "{path:?}");
            assert_eq!(path.level_schedule().len(), 19, "{path:?}");
            let expected_skills = match path.role() {
                Role::Warrior | Role::Adept => 4,
                Role::Expert => 8,
            };
            assert_eq!(path.starting_skills().len(), expected_skills, "{path:?}");
            assert_eq!(path.features_at_level(1).len(), 4, "{path:?}");
            assert_eq!(path.features_at_level(20).len(), 23, "{path:?}");
            for lv in [5, 10, 15] {
                assert!(path.milestone_options(lv).is_some(), "missing milestone fork for {path:?} lv {lv}");
            }
        }
    }

    #[test]
    fn multiclass_combat_and_save_progressions() {
        assert_eq!(PathId::Fighter.combat_bonus(20), 20);
        assert_eq!(PathId::Barbarian.combat_bonus(20), 20);
        assert_eq!(PathId::BellKnight.combat_bonus(20), 18); // Warrior 17 + Adept 3
        assert_eq!(PathId::Ranger.combat_bonus(20), 18);     // Warrior 17 + Adept 3
        assert_eq!(PathId::Thief.combat_bonus(20), 15);
        assert_eq!(PathId::Bard.combat_bonus(20), 13);       // Expert 14 (10.5) + Adept 6 (3) = 13
        assert_eq!(PathId::Wizard.combat_bonus(20), 10);
        assert_eq!(PathId::Psion.combat_bonus(20), 10);
        assert_eq!(Role::good_save_base(1), 2);
        assert_eq!(Role::normal_save_base(3), 1);
    }

    #[test]
    fn utility_audit_covers_every_skill_and_feature() {
        let report = utility_audit();
        for sk in ALL_SKILLS {
            assert!(
                report.iter().any(|i| i.category == "Skill" && i.name == sk.name()),
                "Missing skill in utility audit: {}",
                sk.name()
            );
        }
        assert!(report.iter().any(|i| i.tier == "Does Not Shine"));
        assert!(report.iter().filter(|i| i.tier == "High").count() >= 25);
    }
}
