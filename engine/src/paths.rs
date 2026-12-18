use serde::{Deserialize, Serialize};

// Authentic True20 Revised Edition + Trungeon-anchored role-path model.
// Three shared roles (Warrior, Adept, Expert), six predetermined launch paths,
// six classic backgrounds, twenty skills, and fourteen Nature traits (7 Virtues / 7 Vices).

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
    Wizard,
    Cleric,
    Thief,
    Assassin,
}

impl Default for PathId {
    fn default() -> Self {
        PathId::Fighter
    }
}

pub const ALL_PATHS: [PathId; 6] = [
    PathId::Fighter,
    PathId::Defender,
    PathId::Wizard,
    PathId::Cleric,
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
    Search,
    SenseMotive,
    SleightOfHand,
    Stealth,
    Survival,
    Swim,
}

pub const ALL_SKILLS: [SkillId; 20] = [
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
            SkillId::Search => "Search",
            SkillId::SenseMotive => "Sense Motive",
            SkillId::SleightOfHand => "Sleight of Hand",
            SkillId::Stealth => "Stealth",
            SkillId::Survival => "Survival",
            SkillId::Swim => "Swim",
        }
    }

    #[allow(dead_code)]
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
            SkillId::Search => "search",
            SkillId::SenseMotive => "sense_motive",
            SkillId::SleightOfHand => "sleight_of_hand",
            SkillId::Stealth => "stealth",
            SkillId::Survival => "survival",
            SkillId::Swim => "swim",
        }
    }

    #[allow(dead_code)]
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
            SkillId::Bluff | SkillId::Diplomacy | SkillId::GatherInfo | SkillId::Intimidate => 5,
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
            SkillId::Acrobatics => "Tumble past foes, keep footing on black ice",
            SkillId::Arcana => "Read Saint niches, bell echoes, and magical wards",
            SkillId::Bluff => "Combat Feint, misdirect patrols, and fast-talk NPCs",
            SkillId::Climb => "Scale broken shafts and escape deep cistern ledges",
            SkillId::Concentration => "Hold focus under injury and read ancient echoes",
            SkillId::Craft => "Repair gear, temper blades at forges, spot forgeries",
            SkillId::Diplomacy => "Parley with intelligent foes, shift town Attitudes, haggle",
            SkillId::DisableDevice => "Disarm glass-stair traps and pick locked coffers/strongboxes",
            SkillId::EscapeArtist => "Slip grapples, webs, and retreat from tight passages",
            SkillId::GatherInfo => "Learn Warden secrets, floor landmarks, and alley rumors in town",
            SkillId::Intimidate => "Demoralize foes in combat and bully brigands or rivals",
            SkillId::Jump => "Clear flooded trenches and collapsing cistern spans",
            SkillId::Medicine => "Stabilize Dying, treat wounds/frostbite, heal townsfolk",
            SkillId::Notice => "Spot ambushes for Surprise rounds and notice hidden clues",
            SkillId::Search => "Uncover glass-stair triggers, secret niches, and hidden stashes",
            SkillId::SenseMotive => "Assessment in duels, spot Doubles, catch liars & rigged chests",
            SkillId::SleightOfHand => "Lift keys from rivals and cutpurses without bloodshed",
            SkillId::Stealth => "Bypass patrols, scout Wardens, open fights with Sneak Attack",
            SkillId::Survival => "Resist freezing cold checks (+2/+4) and track roaming foes",
            SkillId::Swim => "Cross flooded Cistern channels and retrieve sunken relics",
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
    #[allow(dead_code)]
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
            (Background::Haffin, SkillId::Stealth) => 6, // +4 Small +2 Talented
            (Background::Gnodar, SkillId::Stealth) => 4, // +4 Small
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

    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        ALL_VIRTUES
            .into_iter()
            .find(|v| v.id().eq_ignore_ascii_case(s) || v.name().eq_ignore_ascii_case(s))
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

    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        ALL_VICES
            .into_iter()
            .find(|v| v.id().eq_ignore_ascii_case(s) || v.name().eq_ignore_ascii_case(s))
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
    // Defender Handbook Feats (from Trungeon)
    Interpose,
    Aggravate,
    ArmoredCounterattack,
    CounterattackOpportunity,
    Indomitable,
    DrainingDefense,
    // Expert / Stealth / Social Feats
    SneakAttack,
    DefensiveRoll,
    Evasion,
    ImprovedEvasion,
    UncannyDodge,
    LightSleeper,
    Assessment,
    ImprovisedTools,
    SecondChanceTraps,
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
    // Supernatural Powers (Adept feats in True20)
    FireShaping,
    ElementalBlast,
    LightShaping,
    SecondSight,
    EnhanceAbility,
    ElementalWeapon,
    ColdShaping,
    Cure,
    SupernaturalFocusCure,
    SupernaturalFocusBlast,
    Ward,
    TruthReading,
    MindTouch,
    BodyControl,
    ElementalResistance,
    MoveObject,
    DrainVitality,
    Empower,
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
            Feature::FireShaping => "Fire Shaping",
            Feature::ElementalBlast => "Elemental Blast",
            Feature::LightShaping => "Light Shaping",
            Feature::SecondSight => "Second Sight",
            Feature::EnhanceAbility => "Enhance Ability",
            Feature::ElementalWeapon => "Elemental Weapon",
            Feature::ColdShaping => "Cold Shaping",
            Feature::Cure => "Cure",
            Feature::SupernaturalFocusCure => "Supernatural Focus (Cure)",
            Feature::SupernaturalFocusBlast => "Supernatural Focus (Blast)",
            Feature::Ward => "Ward",
            Feature::TruthReading => "Truth-Reading",
            Feature::MindTouch => "Mind Touch",
            Feature::BodyControl => "Body Control",
            Feature::ElementalResistance => "Elemental Resistance",
            Feature::MoveObject => "Move Object",
            Feature::DrainVitality => "Drain Vitality",
            Feature::Empower => "Empower",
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
        )
    }

    pub fn summary(self) -> &'static str {
        match self {
            Feature::WeaponTraining => "Proficient with martial melee weapons.",
            Feature::LightArmorTraining => "Wear light armor with no penalty.",
            Feature::HeavyArmorTraining => "Wear heavy mail and plate without penalty.",
            Feature::ShieldTraining => "Wield shields for full Defense bonus.",
            Feature::AttackFocus => "+1 to attack rolls with path weapons.",
            Feature::AttackSpecialization => "+1 damage bonus (+1 Toughness DC).",
            Feature::GreaterAttackFocus => "Additional +1 attack with path weapons.",
            Feature::GreaterAttackSpecialization => "Additional +1 damage bonus.",
            Feature::Cleave => "Downing a foe grants an immediate follow-up strike against another foe.",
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
            Feature::QuickDraw => "Instant gear/stance readiness and first-round poise.",
            Feature::Endurance => "+4 Fortitude against cold exposure and fatigue.",
            Feature::Tireless => "Reduces fatigue penalties and speeds recovery.",
            Feature::Diehard => "Act while Disabled without falling Dying on a minor miss.",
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
            Feature::FireShaping => "Ignite hearths/ropes, burn foes (Reflex), and halt Troll regeneration.",
            Feature::ElementalBlast => "Direct ranged bolt of elemental flame (Toughness save).",
            Feature::LightShaping => "Reveal rooms, dazzle foes, comfort lost souls, sear Vampires.",
            Feature::SecondSight => "Sense traps, hidden alcoves, ambushers, and Double disguises.",
            Feature::EnhanceAbility => "Temporarily boost key ability (+2/+4) for combat or parley.",
            Feature::ElementalWeapon => "Wreathe held weapon in fire (+2 damage, halts Troll regen).",
            Feature::ColdShaping => "Freeze and slow foes (Fortitude save) or chill forge hazards.",
            Feature::Cure => "Supernatural healing of injuries/stabilization in town or dungeon.",
            Feature::SupernaturalFocusCure => "+3 to Cure power checks.",
            Feature::SupernaturalFocusBlast => "+3 to Elemental Blast power checks.",
            Feature::Ward => "Supernatural barrier granting +2 to +4 Defense and save protection.",
            Feature::TruthReading => "Automatically pierce lies in town intrigue, riddles, and parley.",
            Feature::MindTouch => "Telepathic contact (+4 Parley Diplomacy/Sense Motive, read thoughts).",
            Feature::BodyControl => "Slow cold exposure and halve fatigue/injury recovery time.",
            Feature::ElementalResistance => "Resist frostfire, dragon breath, and extreme cold.",
            Feature::MoveObject => "Telekinetic trip/disarm or retrieve distant treasure safely.",
            Feature::DrainVitality => "Fortitude-save siphon that weakens a foe and restores you.",
            Feature::Empower => "Boost supernatural power save DCs and damage by +2.",
        }
    }
}

impl PathId {
    #[allow(dead_code)]
    pub fn id(self) -> &'static str {
        match self {
            PathId::Fighter => "fighter",
            PathId::Defender => "defender",
            PathId::Wizard => "wizard",
            PathId::Cleric => "cleric",
            PathId::Thief => "thief",
            PathId::Assassin => "assassin",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PathId::Fighter => "Fighter",
            PathId::Defender => "Defender",
            PathId::Wizard => "Wizard",
            PathId::Cleric => "Cleric",
            PathId::Thief => "Thief",
            PathId::Assassin => "Assassin",
        }
    }

    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        ALL_PATHS
            .into_iter()
            .find(|p| p.id().eq_ignore_ascii_case(s) || p.name().eq_ignore_ascii_case(s))
    }

    pub fn role(self) -> Role {
        match self {
            PathId::Fighter | PathId::Defender => Role::Warrior,
            PathId::Wizard | PathId::Cleric => Role::Adept,
            PathId::Thief | PathId::Assassin => Role::Expert,
        }
    }

    pub fn good_save(self) -> SaveKind {
        match self.role() {
            Role::Warrior => SaveKind::Fortitude,
            Role::Adept => SaveKind::Will,
            Role::Expert => SaveKind::Reflex,
        }
    }

    /// Key ability index for Adept powers (3=INT for Wizard, 4=WIS for Cleric, 5=CHA fallback)
    pub fn power_ability_index(self) -> usize {
        match self {
            PathId::Wizard => 3,
            PathId::Cleric => 4,
            _ => 5,
        }
    }

    #[allow(dead_code)]
    pub fn tagline(self) -> &'static str {
        match self {
            PathId::Fighter => "Warrior • Master of blades, Cleave, and relentless offense.",
            PathId::Defender => "Warrior • Heavy armor, counterattacks, and unbreakable poise.",
            PathId::Wizard => "Adept (INT) • Fire Shaping, Elemental Blast, Light, and arcane sight.",
            PathId::Cleric => "Adept (WIS) • Cure, Ward, Truth-Reading, and town diplomacy.",
            PathId::Thief => "Expert • Traps, locks, Stealth, Diplomacy, and nimble escapes.",
            PathId::Assassin => "Expert • Sneak Attack, Assessment, Intimidate, and lethal precision.",
        }
    }

    /// Suggested 6-point starting spread [STR, DEX, CON, INT, WIS, CHA]
    pub fn suggested_abilities(self) -> [i32; 6] {
        match self {
            PathId::Fighter => [2, 2, 1, 0, 1, 0],
            PathId::Defender => [1, 1, 2, 0, 1, 1],
            PathId::Wizard => [0, 1, 1, 2, 2, 0],
            PathId::Cleric => [0, 0, 1, 1, 2, 2],
            PathId::Thief => [0, 2, 0, 1, 1, 2],
            PathId::Assassin => [1, 2, 0, 1, 1, 1],
        }
    }

    /// Ability increase priority at True20 levels 6, 12, 18
    pub fn ability_growth(self) -> [usize; 3] {
        match self {
            PathId::Fighter => [0, 2, 1],  // STR, CON, DEX
            PathId::Defender => [2, 0, 4], // CON, STR, WIS
            PathId::Wizard => [3, 4, 2],   // INT, WIS, CON
            PathId::Cleric => [4, 5, 2],   // WIS, CHA, CON
            PathId::Thief => [1, 5, 3],    // DEX, CHA, INT
            PathId::Assassin => [1, 0, 4], // DEX, STR, WIS
        }
    }

    /// Predetermined starting Good skills (Trungeon D81/D95 baseline)
    pub fn starting_skills(self) -> &'static [SkillId] {
        match self {
            PathId::Fighter => &[
                SkillId::Climb,
                SkillId::Jump,
                SkillId::Notice,
                SkillId::Intimidate,
            ],
            PathId::Defender => &[
                SkillId::Notice,
                SkillId::SenseMotive,
                SkillId::Bluff,
                SkillId::Medicine,
            ],
            PathId::Wizard => &[
                SkillId::Concentration,
                SkillId::Arcana,
                SkillId::Notice,
                SkillId::SenseMotive,
            ],
            PathId::Cleric => &[
                SkillId::Concentration,
                SkillId::Medicine,
                SkillId::Arcana,
                SkillId::Diplomacy,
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
            PathId::Fighter => &[
                SkillId::Survival,
                SkillId::Diplomacy,
                SkillId::SenseMotive,
                SkillId::Craft,
                SkillId::Swim,
                SkillId::GatherInfo,
            ],
            PathId::Defender => &[
                SkillId::Diplomacy,
                SkillId::Intimidate,
                SkillId::Survival,
                SkillId::Craft,
                SkillId::Climb,
                SkillId::GatherInfo,
            ],
            PathId::Wizard => &[
                SkillId::Search,
                SkillId::Craft,
                SkillId::Diplomacy,
                SkillId::GatherInfo,
                SkillId::Medicine,
                SkillId::Bluff,
            ],
            PathId::Cleric => &[
                SkillId::SenseMotive,
                SkillId::Notice,
                SkillId::GatherInfo,
                SkillId::Survival,
                SkillId::Search,
                SkillId::Craft,
            ],
            PathId::Thief => &[
                SkillId::Diplomacy,
                SkillId::SleightOfHand,
                SkillId::GatherInfo,
                SkillId::SenseMotive,
                SkillId::Survival,
                SkillId::Craft,
            ],
            PathId::Assassin => &[
                SkillId::SleightOfHand,
                SkillId::Search,
                SkillId::DisableDevice,
                SkillId::GatherInfo,
                SkillId::Survival,
                SkillId::Swim,
            ],
        }
    }

    /// Four predetermined starting feats/powers (Trungeon D81/D111-D113)
    pub fn starting_features(self) -> [Feature; 4] {
        match self {
            PathId::Fighter => [
                Feature::AttackFocus,
                Feature::WeaponTraining,
                Feature::LightArmorTraining,
                Feature::ShieldTraining,
            ],
            PathId::Defender => [
                Feature::WeaponTraining,
                Feature::LightArmorTraining,
                Feature::HeavyArmorTraining,
                Feature::Interpose,
            ],
            PathId::Wizard => [
                Feature::FireShaping,
                Feature::ElementalBlast,
                Feature::LightShaping,
                Feature::SecondSight,
            ],
            PathId::Cleric => [
                Feature::Cure,
                Feature::LightArmorTraining,
                Feature::SecondSight,
                Feature::SkillFocusMedicine,
            ],
            PathId::Thief => [
                Feature::SkillFocusDisable,
                Feature::SkillFocusSearch,
                Feature::LightArmorTraining,
                Feature::DefensiveRoll,
            ],
            PathId::Assassin => [
                Feature::SneakAttack,
                Feature::WeaponTraining,
                Feature::LightArmorTraining,
                Feature::LightSleeper,
            ],
        }
    }

    /// Predetermined level 2..=20 True20 unlock schedule (19 entries, index = level - 2).
    /// Anchored to Trungeon's `path-proposals.md` (D114).
    pub fn level_schedule(self) -> [Feature; 19] {
        match self {
            PathId::Fighter => [
                Feature::AttackSpecialization,       // Lv 2
                Feature::Cleave,                     // Lv 3
                Feature::QuickDraw,                  // Lv 4
                Feature::GreatFortitude,             // Lv 5
                Feature::Tough,                      // Lv 6
                Feature::ImprovedInitiative,         // Lv 7
                Feature::Endurance,                  // Lv 8
                Feature::AccurateAttack,             // Lv 9
                Feature::ImprovedCritical,           // Lv 10
                Feature::DodgeFocus,                 // Lv 11
                Feature::Tough,                      // Lv 12
                Feature::Assessment,                 // Lv 13
                Feature::GreaterAttackFocus,         // Lv 14
                Feature::Tireless,                   // Lv 15
                Feature::IronWill,                   // Lv 16
                Feature::GreaterAttackSpecialization,// Lv 17
                Feature::Tough,                      // Lv 18
                Feature::AllOutAttack,               // Lv 19
                Feature::PowerAttack,                // Lv 20
            ],
            PathId::Defender => [
                Feature::ImprovedDefense,            // Lv 2
                Feature::Tough,                      // Lv 3
                Feature::ShieldTraining,             // Lv 4
                Feature::Aggravate,                  // Lv 5
                Feature::AttackFocus,                // Lv 6
                Feature::AttackSpecialization,       // Lv 7
                Feature::ArmoredCounterattack,       // Lv 8
                Feature::DefensiveAttack,            // Lv 9
                Feature::GreatFortitude,             // Lv 10
                Feature::Diehard,                    // Lv 11
                Feature::Tough,                      // Lv 12
                Feature::CounterattackOpportunity,   // Lv 13
                Feature::IronWill,                   // Lv 14
                Feature::Indomitable,                // Lv 15
                Feature::DodgeFocus,                 // Lv 16
                Feature::DrainingDefense,            // Lv 17
                Feature::Tough,                      // Lv 18
                Feature::UncannyDodge,               // Lv 19
                Feature::Tough,                      // Lv 20
            ],
            PathId::Wizard => [
                Feature::EnhanceAbility,             // Lv 2
                Feature::ElementalWeapon,            // Lv 3
                Feature::MindTouch,                  // Lv 4
                Feature::Ward,                       // Lv 5
                Feature::ColdShaping,                // Lv 6
                Feature::BodyControl,                // Lv 7
                Feature::MoveObject,                 // Lv 8
                Feature::ElementalResistance,        // Lv 9
                Feature::IronWill,                   // Lv 10
                Feature::DodgeFocus,                 // Lv 11
                Feature::SupernaturalFocusBlast,     // Lv 12
                Feature::TruthReading,               // Lv 13
                Feature::ImprovedInitiative,         // Lv 14
                Feature::Empower,                    // Lv 15
                Feature::GreatFortitude,             // Lv 16
                Feature::Tough,                      // Lv 17
                Feature::Empower,                    // Lv 18
                Feature::Endurance,                  // Lv 19
                Feature::DrainVitality,              // Lv 20
            ],
            PathId::Cleric => [
                Feature::SupernaturalFocusCure,      // Lv 2
                Feature::ShieldTraining,             // Lv 3
                Feature::Ward,                       // Lv 4
                Feature::HeavyArmorTraining,         // Lv 5
                Feature::TruthReading,               // Lv 6
                Feature::AttackFocus,                // Lv 7
                Feature::MindTouch,                  // Lv 8
                Feature::ImprovedDefense,            // Lv 9
                Feature::IronWill,                   // Lv 10
                Feature::DrainVitality,              // Lv 11
                Feature::SkillFocusDiplomacy,        // Lv 12
                Feature::Tough,                      // Lv 13
                Feature::ElementalResistance,        // Lv 14
                Feature::AccurateAttack,             // Lv 15
                Feature::BodyControl,                // Lv 16
                Feature::Empower,                    // Lv 17
                Feature::GreatFortitude,             // Lv 18
                Feature::Tough,                      // Lv 19
                Feature::Empower,                    // Lv 20
            ],
            PathId::Thief => [
                Feature::ImprovisedTools,            // Lv 2
                Feature::SecondChanceTraps,          // Lv 3
                Feature::Evasion,                    // Lv 4
                Feature::DefensiveRoll,              // Lv 5
                Feature::SneakAttack,                // Lv 6
                Feature::LightningReflexes,          // Lv 7
                Feature::UncannyDodge,               // Lv 8
                Feature::FastFeint,                  // Lv 9
                Feature::DefensiveRoll,              // Lv 10
                Feature::ImprovedEvasion,            // Lv 11
                Feature::SneakAttack,                // Lv 12
                Feature::HideInPlainSight,           // Lv 13
                Feature::SkillMastery,               // Lv 14
                Feature::DefensiveRoll,              // Lv 15
                Feature::Connected,                  // Lv 16
                Feature::Taunt,                      // Lv 17
                Feature::SneakAttack,                // Lv 18
                Feature::DodgeFocus,                 // Lv 19
                Feature::CripplingStrike,            // Lv 20
            ],
            PathId::Assassin => [
                Feature::AttackFocus,                // Lv 2
                Feature::Assessment,                 // Lv 3
                Feature::UncannyDodge,               // Lv 4
                Feature::SneakAttack,                // Lv 5
                Feature::DodgeFocus,                 // Lv 6
                Feature::Evasion,                    // Lv 7
                Feature::QuickDraw,                  // Lv 8
                Feature::DefensiveRoll,              // Lv 9
                Feature::SneakAttack,                // Lv 10
                Feature::ImprovedInitiative,         // Lv 11
                Feature::AttackSpecialization,       // Lv 12
                Feature::LightningReflexes,          // Lv 13
                Feature::FastFeint,                  // Lv 14
                Feature::SneakAttack,                // Lv 15
                Feature::HideInPlainSight,           // Lv 16
                Feature::ImprovedCritical,           // Lv 17
                Feature::DodgeFocus,                 // Lv 18
                Feature::DefensiveRoll,              // Lv 19
                Feature::CripplingStrike,            // Lv 20
            ],
        }
    }

    #[allow(dead_code)]
    pub fn starting_weapon_name(self) -> &'static str {
        match self {
            PathId::Fighter | PathId::Defender => "Short sword",
            PathId::Wizard => "Ash staff",
            PathId::Cleric => "Ash mace",
            PathId::Thief => "Belt dagger",
            PathId::Assassin => "Stiletto",
        }
    }

    /// Base weapon damage bonus (True20 weapon bonus before STR / upgrades)
    pub fn base_weapon_damage(self) -> i32 {
        match self {
            PathId::Fighter | PathId::Defender => 2,
            PathId::Cleric | PathId::Assassin => 2,
            PathId::Wizard | PathId::Thief => 1,
        }
    }

    /// Weapon critical threat minimum die face (20 normally, 19 for swords/stilettos)
    pub fn base_crit_threat(self) -> i32 {
        match self {
            PathId::Fighter | PathId::Defender | PathId::Assassin => 19,
            PathId::Wizard | PathId::Cleric | PathId::Thief => 20,
        }
    }

    /// Default armor/shield appearance theme
    pub fn uses_arcane_kit(self) -> bool {
        matches!(self, PathId::Wizard)
    }

    pub fn features_at_level(self, level: i32) -> Vec<Feature> {
        let mut out = self.starting_features().to_vec();
        let sched = self.level_schedule();
        let extra = (level - 1).clamp(0, 19) as usize;
        out.extend_from_slice(&sched[..extra]);
        out
    }

    /// Recommended preview look index (0..5) for UI
    /// 0=fighter, 1=wizard, 2=alyssa (Assassin), 3=orinda (Cleric/blonde priestess),
    /// 4=regis (Trungeon Defender), 5=alley_rogue (purple-haired Thief)
    pub fn default_look(self) -> usize {
        match self {
            PathId::Fighter => 0,
            PathId::Wizard => 1,
            PathId::Assassin => 2,
            PathId::Cleric => 3,
            PathId::Defender => 4,
            PathId::Thief => 5,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_paths_match_trungeon_budgets() {
        for path in ALL_PATHS {
            assert_eq!(path.suggested_abilities().iter().sum::<i32>(), 6);
            assert_eq!(path.starting_features().len(), 4);
            assert_eq!(path.level_schedule().len(), 19);
            let expected_skills = match path.role() {
                Role::Warrior | Role::Adept => 4,
                Role::Expert => 8,
            };
            assert_eq!(path.starting_skills().len(), expected_skills);
            assert_eq!(path.features_at_level(1).len(), 4);
            assert_eq!(path.features_at_level(20).len(), 23);
        }
    }

    #[test]
    fn role_combat_and_save_progressions() {
        assert_eq!(Role::Warrior.combat_bonus(1), 1);
        assert_eq!(Role::Warrior.combat_bonus(20), 20);
        assert_eq!(Role::Expert.combat_bonus(1), 0);
        assert_eq!(Role::Expert.combat_bonus(4), 3);
        assert_eq!(Role::Expert.combat_bonus(20), 15);
        assert_eq!(Role::Adept.combat_bonus(1), 0);
        assert_eq!(Role::Adept.combat_bonus(2), 1);
        assert_eq!(Role::Adept.combat_bonus(20), 10);
        assert_eq!(Role::good_save_base(1), 2);
        assert_eq!(Role::good_save_base(2), 3);
        assert_eq!(Role::good_save_base(3), 3);
        assert_eq!(Role::normal_save_base(1), 0);
        assert_eq!(Role::normal_save_base(3), 1);
    }
}
