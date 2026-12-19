use super::*;
use crate::paths::{
    Background, Feature, PathId, Role, SaveKind, SkillId, Vice, Virtue, ALL_SKILLS,
    BONUS_SKILL_CHOICES, HUMAN_BONUS_FEATS,
};
use crate::powers::{effective_power_rank_for_path, CastingState, PowerId, ALL_POWERS};
use crate::rules::{Attitude, InitiativeInfo, RollRecord};
use crate::social::{default_residents, ActiveScene, ResidentId, ResidentState};

// True20 Revised + Fantasy Paths hero creation, 11 role-paths,
// 6 backgrounds, 21 live skills, Nature (Virtue & Vice), consumables belt,
// branching milestone picks, Ironbell challenge mode, and Hearthcross town loop.

pub const RELICS: [(&str, &str); 20] = [
    ("Saint’s brass compass", "Its needle points to the bell. Even through stone."),
    ("Widow’s ice cleats", "Two pairs of initials are scratched in the iron."),
    ("The choir’s little eye", "It blinks whenever thou singest off key."),
    ("Bellfounder’s clasp", "The clasp is still hot. The forge died ages ago."),
    ("The moon’s lost penny", "On one side, a king. On the other, his debts."),
    ("Thread of summer", "Sunlight leaks from the end of the spool."),
    ("The tooth of the mill", "It still bites. Handle by the blunt end."),
    ("Glass slippers", "Each step sounds like a tiny toast."),
    ("A sailor’s wedding band", "Hold it to thy ear. Hear the tide come in."),
    ("The hollow heart", "Thy pulse now has an echo."),
    ("Stag of the first snow", "A crown of antlers grows across the metal."),
    ("The baker’s banner", "It smells of hot bread and very bad ideas."),
    ("A lightning rod", "Thunder follows, three rooms late."),
    ("Two left feet", "They fit. Best ask no questions."),
    ("A ring of keys", "Only one key. Only one door left to find."),
    ("The queen’s last scale", "A tiny dragon sleeps inside the silver."),
    ("The butcher’s plate", "It hath blocked a hundred blades."),
    ("The moth king’s shroud", "Somehow, there is no hole in it."),
    ("A shard of dawn", "Thy shadow jumps back a pace."),
    ("Boots of the last watch", "They remember every step home."),
];

pub const FEATS: [&str; 6] = [
    "Dodge Focus",
    "Wealthy",
    "Great Fortitude",
    "Iron Will",
    "Lightning Reflexes",
    "Connected",
];

pub const KEYS: [&str; 6] = ["weapon", "boots", "ring", "armor", "shield", "cloak"];

const KIT: [[&str; 5]; 14] = [
    // 0: Fighter / Defender Swords
    ["Short sword", "Arming sword", "Falchion", "Sun steel", "Sword of the watch"],
    // 1: Boots
    ["Bare feet", "Trail boots", "Grip soles", "Wyrmhide boots", "Seven-league boots"],
    // 2: Rings
    ["No ring", "Tin signet", "Moonstone ring", "Eye of glass", "Band of the North"],
    // 3: Armor
    ["Clothes", "Leather", "Mail", "Scale mail", "Star plate"],
    // 4: Shields
    ["No shield", "Buckler", "Kite shield", "Tower shield", "Winter gate"],
    // 5: Cloaks
    ["No cloak", "Wool cloak", "Fur mantle", "Court mantle", "Royal ermine"],
    // 6: Wizard Staves
    ["Ash staff", "Yew staff", "Copper crook", "Staff of sparks", "Starfall staff"],
    // 7: Cleric Maces
    ["Ash mace", "Iron flanged mace", "Bell-brass mace", "Sunlit morningstar", "Mace of Dawn"],
    // 8: Thief / Assassin Daggers
    ["Belt dagger", "Iron dagger", "Glass stiletto", "Whisper blade", "Shadowfang"],
    // 9: Frost-Reaver (Barbarian) Axes
    ["Iron handaxe", "Bearded axe", "Rime greataxe", "Glacier cleaver", "Winterfang"],
    // 10: Bell-Knight (Paladin) Oath-Blades
    ["Oath blade", "Belfry longsword", "Blessed claymore", "Dawnbringer", "Bell-Keeper's Edge"],
    // 11: Frost-Strider (Ranger) Bows
    ["Yew bow", "Horn recurve", "Frost-ash longbow", "Gale-string bow", "Starlight bow"],
    // 12: Mind-Seer (Psion) Psi-Orbs
    ["Quartz focus", "Amethyst orb", "Astral prism", "Third-Eye sphere", "Crown of Echoes"],
    // 13: Bell-Skald (Bard) Battle-Lutes
    ["Pine lute", "Bell-bronze lyre", "Silver-strung lute", "Hearthcross harp", "Choir-Master's Lute"],
];

const WIZARD_ARMOR: [[&str; 5]; 2] = [
    ["Clothes", "Padded robe", "Silk ward", "Frostweave", "Dragon silk"],
    ["No ward", "Rune disc", "Mirror disc", "Astral seal", "Moon aegis"],
];

/// True20 Alchemical & Adventuring Consumables Belt
#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Consumables {
    pub alchemists_fire: i32,
    pub antitoxin: i32,
    pub warming_draught: i32,
    pub thieves_picks: i32,
    pub smoke_bomb: i32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Hero {
    pub path: PathId,
    pub background: Background,
    pub virtue: Virtue,
    pub vice: Vice,
    pub ability: [i32; 6],
    pub feat: usize,
    pub bonus_skill: usize,
    pub boots: i32,
    pub ring: i32,
    pub shield: i32,
    pub pennies: i64,
    pub interest: i32,
    pub victories: u32,
    pub hunts: u32,
    pub danger: i32,
    pub patrols: u32,
    pub finds: [bool; 21],
    pub relics: Vec<String>,
    pub reputation: i32,
    pub casting: CastingState,
    pub expertise_skill: Option<SkillId>,
    pub expertise_until: u64,
    pub improved_next: bool,
    pub extra_effort: bool,
    pub draining_defense: bool,
    pub residents: Vec<ResidentState>,
    pub seen_species: Vec<usize>,
    pub assessed_species: Vec<usize>,
    pub resolved_scenes: Vec<String>,
    pub active_scene: Option<ActiveScene>,
    pub stronghouse_raided: bool,
    pub rolls: Vec<RollRecord>,
    pub risk_since_payday: bool,
    // === Twenty Below 3.0 Additions (all #[serde(default)] for full save compatibility) ===
    pub ironbell: bool,
    pub milestone_picks: Vec<(i32, Feature)>,
    pub consumables: Consumables,
    pub town_threat: i32,
    pub peddler_exposed: bool,
    pub muggings_stopped: u32,
    pub kestrel_stage: u8,
    pub kestrel_ally: bool,
    pub antitoxin_until: u64,
    pub raging_rounds: i32,
    pub rage_fatigued: bool,
    pub inspire_bonus: i32,
    pub smite_primed: bool,
    pub setup_bonus: i32,
    pub duel_round: u32,
    pub initiative: InitiativeInfo,
    pub busked_today: bool,
}

impl Default for Hero {
    fn default() -> Self {
        Self::for_path(PathId::Fighter)
    }
}

impl Hero {
    pub fn start(wizard: bool) -> Self {
        Self::for_path(if wizard { PathId::Wizard } else { PathId::Fighter })
    }

    pub fn for_path(path: PathId) -> Self {
        let mut consumables = Consumables {
            warming_draught: 1,
            ..Default::default()
        };
        if matches!(path, PathId::Thief | PathId::Assassin | PathId::Bard) {
            consumables.thieves_picks = 1;
            consumables.smoke_bomb = 1;
        } else if matches!(path, PathId::Fighter | PathId::Barbarian | PathId::BellKnight | PathId::Ranger) {
            consumables.alchemists_fire = 1;
        } else {
            consumables.antitoxin = 1;
        }
        Self {
            path,
            background: Background::Human,
            virtue: match path {
                PathId::Cleric | PathId::BellKnight => Virtue::Kindness,
                PathId::Defender | PathId::Ranger => Virtue::Patience,
                PathId::Fighter | PathId::Barbarian => Virtue::Diligence,
                PathId::Wizard | PathId::Psion => Virtue::Humility,
                PathId::Thief | PathId::Bard => Virtue::Charity,
                PathId::Assassin => Virtue::Temperance,
            },
            vice: match path {
                PathId::Thief => Vice::Greed,
                PathId::Assassin => Vice::Envy,
                PathId::Fighter | PathId::Barbarian => Vice::Wrath,
                PathId::Wizard | PathId::Psion | PathId::Cleric | PathId::BellKnight => Vice::Pride,
                PathId::Defender | PathId::Ranger => Vice::Sloth,
                PathId::Bard => Vice::Lust,
            },
            ability: path.suggested_abilities(),
            feat: 0,
            bonus_skill: 0,
            boots: 0,
            ring: 0,
            shield: 0,
            pennies: 0,
            interest: 0,
            victories: 0,
            hunts: 0,
            danger: 0,
            patrols: 0,
            finds: [false; 21],
            relics: Vec::new(),
            reputation: 0,
            casting: CastingState::default(),
            expertise_skill: None,
            expertise_until: 0,
            improved_next: false,
            extra_effort: false,
            draining_defense: false,
            residents: default_residents(),
            seen_species: Vec::new(),
            assessed_species: Vec::new(),
            resolved_scenes: Vec::new(),
            active_scene: None,
            stronghouse_raided: false,
            rolls: Vec::new(),
            risk_since_payday: true,
            ironbell: false,
            milestone_picks: Vec::new(),
            consumables,
            town_threat: 6,
            peddler_exposed: false,
            muggings_stopped: 0,
            kestrel_stage: 0,
            kestrel_ally: false,
            antitoxin_until: 0,
            raging_rounds: 0,
            rage_fatigued: false,
            inspire_bonus: 0,
            smite_primed: false,
            setup_bonus: 0,
            duel_round: 0,
            initiative: InitiativeInfo::default(),
            busked_today: false,
        }
    }

    pub fn valid(&self) -> bool {
        self.valid_draft() && self.ability.iter().sum::<i32>() == 6
    }

    fn valid_draft(&self) -> bool {
        (0..10000).contains(&self.pennies)
            && (0..=12).contains(&self.danger)
            && self.feat < FEATS.len()
            && self.bonus_skill < BONUS_SKILL_CHOICES.len()
            && self.ability.iter().all(|x| (-2..=5).contains(x))
            && self.ability.iter().sum::<i32>() <= 6
            && [self.boots, self.ring, self.shield]
                .iter()
                .all(|n| (0..=4).contains(n))
    }

    /// Supports 8-field (1.2), 11-field (2.0), and 12-field (3.0 with trailing `ironbell` 0/1) formats!
    pub fn custom_path(path: PathId, choice: &str) -> Option<Self> {
        Self::draft_path(path, choice).filter(Self::valid)
    }

    #[allow(dead_code)]
    pub fn custom(wizard: bool, choice: &str) -> Option<Self> {
        Self::custom_path(if wizard { PathId::Wizard } else { PathId::Fighter }, choice)
    }

    #[allow(dead_code)]
    pub fn draft(wizard: bool, choice: &str) -> Option<Self> {
        Self::draft_path(if wizard { PathId::Wizard } else { PathId::Fighter }, choice)
    }

    pub fn draft_path(path: PathId, choice: &str) -> Option<Self> {
        let v = choice
            .split(',')
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if !matches!(v.len(), 8 | 11 | 12) {
            return None;
        }
        if v[..6].iter().any(|x| !(0..=5).contains(x)) {
            return None;
        }
        if v[6] < 0 || v[6] as usize >= FEATS.len() {
            return None;
        }
        let max_skills = if v.len() == 8 { 3 } else { BONUS_SKILL_CHOICES.len() };
        if v[7] < 0 || v[7] as usize >= max_skills {
            return None;
        }
        let mut hero = Self::for_path(path);
        hero.ability.copy_from_slice(&v[..6]);
        hero.feat = v[6] as usize;
        hero.bonus_skill = v[7] as usize;
        if v.len() >= 11 {
            let bg = usize::try_from(v[8]).ok()?;
            let vi = usize::try_from(v[9]).ok()?;
            let vc = usize::try_from(v[10]).ok()?;
            hero.background = *crate::paths::ALL_BACKGROUNDS.get(bg)?;
            hero.virtue = *crate::paths::ALL_VIRTUES.get(vi)?;
            hero.vice = *crate::paths::ALL_VICES.get(vc)?;
        }
        if v.len() == 12 {
            hero.ironbell = v[11] != 0;
        }
        hero.valid_draft().then_some(hero)
    }
}

impl Game {
    pub fn role(&self) -> Role {
        self.hero.path.role()
    }

    pub fn scores(&self) -> [i32; 6] {
        let mut a = self.hero.ability;
        let bg = self.hero.background.ability_mods();
        for i in 0..6 {
            a[i] += bg[i];
        }
        let growth = self.hero.path.ability_growth();
        for i in 0..(self.level / 6).min(3) {
            a[growth[i as usize]] += 1;
        }
        // Fine cloaks raise Charisma (+1 at tier 3, +2 at tier 4)
        a[5] += (self.cloak - 2).max(0);
        // Active Enhance Ability boosts path's primary ability by +2
        if self.hero.casting.enhance_active(self.minutes) {
            a[self.hero.path.primary_ability_index()] += 2;
        }
        // Frost-Reaver active Rage boosts STR & CON!
        if self.hero.raging_rounds > 0 {
            let r_bonus = 2 + (self.feature_count(Feature::Rage) - 1) / 2;
            a[0] += r_bonus;
            a[2] += r_bonus;
        }
        a
    }

    pub fn features(&self) -> Vec<Feature> {
        let mut list = self
            .hero
            .path
            .features_at_level_with_picks(self.level, &self.hero.milestone_picks);
        if self.hero.background == Background::Human {
            if let Some(&f) = HUMAN_BONUS_FEATS.get(self.hero.feat) {
                list.push(f);
            }
        }
        match self.hero.background {
            Background::Dvegar => list.push(Feature::GreatFortitude),
            Background::Gnodar => list.push(Feature::IronWill),
            Background::Alfar | Background::Origkar => list.push(Feature::WeaponTraining),
            _ => {}
        }
        list
    }

    pub fn feature_count(&self, target: Feature) -> i32 {
        let count = self.features().into_iter().filter(|&f| f == target).count() as i32;
        match target {
            Feature::Tough => count.min(5),
            Feature::ImprovedDefense => count.min(2),
            _ => count,
        }
    }

    pub fn has_feature(&self, target: Feature) -> bool {
        self.feature_count(target) > 0
    }

    pub fn knows_power(&self, power: PowerId) -> bool {
        self.has_feature(power.feature())
    }

    pub fn known_powers(&self) -> Vec<PowerId> {
        ALL_POWERS
            .into_iter()
            .filter(|&p| self.knows_power(p))
            .collect()
    }

    pub fn power_bonus(&self, power: PowerId) -> i32 {
        let rank = effective_power_rank_for_path(self.hero.path, self.level);
        let key = self.scores()[self.hero.path.power_ability_index()];
        let focus = match power {
            PowerId::Cure if self.has_feature(Feature::SupernaturalFocusCure) => 3,
            PowerId::ElementalBlast if self.has_feature(Feature::SupernaturalFocusBlast) => 3,
            PowerId::PsychicBlast if self.has_feature(Feature::SupernaturalFocusPsychicBlast) => 3,
            _ => 0,
        };
        let conc_help = if self.health.wounds > 0 && self.known_skills().contains(&SkillId::Concentration) {
            1
        } else {
            0
        };
        rank + key + focus + conc_help - self.health.penalty() - self.fatigue
    }

    pub fn power_save_dc(&self) -> i32 {
        let adept_lv = crate::powers::adept_level_for_path(self.hero.path, self.level).max(1);
        let key = self.scores()[self.hero.path.power_ability_index()];
        let empower = self.feature_count(Feature::Empower) * 2;
        10 + (adept_lv + 1) / 2 + key + empower
    }

    pub fn known_skills(&self) -> Vec<SkillId> {
        let mut out: Vec<SkillId> = self.hero.path.starting_skills().to_vec();
        if matches!(self.hero.background, Background::Human | Background::Origkar) {
            if let Some(&s) = BONUS_SKILL_CHOICES.get(self.hero.bonus_skill) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        let int_slots = self.scores()[3].max(0) as usize;
        let mut added = 0;
        for &s in self.hero.path.int_bonus_skill_order() {
            if added >= int_slots {
                break;
            }
            if !out.contains(&s) {
                out.push(s);
                added += 1;
            }
        }
        out
    }

    pub fn expertise_active_for(&self, skill: SkillId) -> bool {
        self.hero.expertise_skill == Some(skill) && self.hero.expertise_until > self.minutes
    }

    pub fn skill_ranks(&self, skill: SkillId) -> i32 {
        let base = if self.known_skills().contains(&skill) {
            self.level + 3
        } else {
            0
        };
        let temp = if self.expertise_active_for(skill) { 4 } else { 0 };
        base + temp
    }

    pub fn skill_total(&self, skill: SkillId) -> i32 {
        let a = self.scores();
        let ranks = self.skill_ranks(skill);
        let abil = a[skill.ability_index()];
        let bg = self.hero.background.skill_bonus(skill);
        let focus = match skill {
            SkillId::DisableDevice if self.has_feature(Feature::SkillFocusDisable) => 3,
            SkillId::Search if self.has_feature(Feature::SkillFocusSearch) => 3,
            SkillId::Medicine if self.has_feature(Feature::SkillFocusMedicine) => 3,
            SkillId::Diplomacy if self.has_feature(Feature::SkillFocusDiplomacy) => 3,
            _ => 0,
        };
        let mut extra = 0;
        match skill {
            SkillId::Notice => {
                if self.has_feature(Feature::LightSleeper) { extra += 4; }
                if self.has_feature(Feature::Familiar) { extra += 2; }
                extra += self.feature_count(Feature::FavoredOpponent);
            }
            SkillId::Stealth => {
                if self.has_feature(Feature::HideInPlainSight) { extra += 4; }
                if self.has_feature(Feature::Trackless) { extra += 3; }
            }
            SkillId::Survival => {
                if self.has_feature(Feature::Track) { extra += 3; }
                if self.has_feature(Feature::Trailblazer) { extra += 2; }
            }
            SkillId::Acrobatics => {
                if self.has_feature(Feature::Trailblazer) { extra += 2; }
            }
            SkillId::EscapeArtist => {
                if self.has_feature(Feature::ImprovedSpeed) { extra += 2; }
            }
            SkillId::DisableDevice => {
                if self.hero.consumables.thieves_picks > 0 { extra += 2; }
            }
            SkillId::Diplomacy => {
                if self.depth == 0 && self.has_feature(Feature::Connected) { extra += 2; }
                if self.has_feature(Feature::Attractive) { extra += 2; }
                if self.has_feature(Feature::SuggestionFeat) { extra += 2; }
                if self.hero.casting.mind_active(self.minutes) { extra += 4; }
            }
            SkillId::Bluff => {
                if self.has_feature(Feature::Attractive) { extra += 2; }
                if self.hero.casting.mind_active(self.minutes) { extra += 2; }
            }
            SkillId::GatherInfo => {
                if self.depth == 0 && self.has_feature(Feature::Connected) { extra += 2; }
                if self.has_feature(Feature::WellInformed) { extra += 3; }
                if self.has_feature(Feature::EideticMemory) { extra += 2; }
            }
            SkillId::Arcana => {
                if self.has_feature(Feature::WellInformed) { extra += 3; }
                if self.has_feature(Feature::EideticMemory) { extra += 2; }
            }
            SkillId::Search => {
                if self.has_feature(Feature::EideticMemory) { extra += 2; }
            }
            SkillId::SenseMotive => {
                if self.hero.casting.mind_active(self.minutes) { extra += 4; }
                if self.has_feature(Feature::HeartReading) { extra += 2; }
            }
            _ => {}
        }
        ranks + abil + bg + focus + extra
    }

    pub fn can_use_skill(&self, skill: SkillId) -> bool {
        !skill.trained_only() || self.skill_ranks(skill) > 0
    }

    /// Legacy index bridge (0=Survival, 1=Search, 2=Sense Motive)
    pub fn skill(&self, i: usize) -> i32 {
        let id = [SkillId::Survival, SkillId::Search, SkillId::SenseMotive][i.min(2)];
        self.skill_total(id)
    }

    pub fn wealth_score(&self) -> i32 {
        5 + self.scores()[5]
            + 4 * i32::from(self.has_feature(Feature::Wealthy))
            + (self.wealth - 1)
    }

    pub fn rate(&self) -> i64 {
        (20 + 6 * self.wealth_score() + 9 * self.scores()[5]) as i64
    }

    pub fn payday(&mut self) {
        let total = self.bank as i64 * self.rate() + self.hero.pennies;
        self.hero.pennies = total % 10000;
        self.hero.interest = (total / 10000) as i32;
        self.bank = (self.bank as i64 + self.hero.interest as i64 + self.wealth as i64)
            .min(900_000_000) as i32;
    }

    pub fn combat_base(&self) -> i32 {
        self.hero.path.combat_bonus(self.level)
    }

    fn lucky_bonus(&self) -> i32 {
        let haffin = self.hero.background == Background::Haffin && self.scores()[5] >= 1;
        let feat_lucky = self.has_feature(Feature::Lucky);
        if haffin || feat_lucky {
            self.scores()[5].max(if feat_lucky { 1 } else { 0 })
        } else {
            0
        }
    }

    pub fn fort(&self) -> i32 {
        let base = self.hero.path.save_base(self.level, SaveKind::Fortitude);
        let anti = if self.hero.antitoxin_until > self.minutes { 3 } else { 0 };
        self.scores()[2]
            + base
            + 2 * i32::from(self.has_feature(Feature::GreatFortitude))
            + self.lucky_bonus()
            + self.hero.inspire_bonus
            + anti
            + self.training[1] / 2
    }

    pub fn reflex(&self) -> i32 {
        let base = self.hero.path.save_base(self.level, SaveKind::Reflex);
        let fam = i32::from(self.has_feature(Feature::Familiar)) * 2;
        let spd = i32::from(self.has_feature(Feature::ImprovedSpeed)) * 2;
        self.scores()[1]
            + base
            + 2 * i32::from(self.has_feature(Feature::LightningReflexes))
            + fam
            + spd
            + self.lucky_bonus()
            + self.hero.inspire_bonus
            + self.hero.boots
    }

    pub fn will(&self) -> i32 {
        let base = self.hero.path.save_base(self.level, SaveKind::Will);
        let ded = i32::from(self.has_feature(Feature::Dedicated));
        let rage_will = if self.hero.raging_rounds > 0 { 2 } else { 0 };
        let pshield = if self.hero.casting.psychic_shield_active(self.minutes) { 3 } else { 0 };
        self.scores()[4]
            + base
            + 2 * i32::from(self.has_feature(Feature::IronWill))
            + ded
            + rage_will
            + pshield
            + self.lucky_bonus()
            + self.hero.inspire_bonus
            + (self.training[2] + 1) / 2
            + self.hero.ring
    }

    pub fn tough(&self) -> i32 {
        let small = if self.hero.background.is_small() { -1 } else { 0 };
        let tough_feats = self.feature_count(Feature::Tough);
        let def_roll = self.feature_count(Feature::DefensiveRoll);
        let armor_val = self.armor * 2;
        self.scores()[2] + small + armor_val + tough_feats + def_roll + (self.training[1] + 2) / 3
    }

    pub fn defence(&self) -> i32 {
        let small = if self.hero.background.is_small() { 1 } else { 0 };
        let dodge = self.feature_count(Feature::DodgeFocus);
        // True20 Canny Dodge (WIS): adds positive WIS to Defense when lightly armored (armor <= 1)
        let canny = if self.has_feature(Feature::CannyDodge) && self.armor <= 1 {
            self.scores()[4].max(0)
        } else {
            0
        };
        let ward = if self.hero.casting.ward_active(self.minutes) { 3 } else { 0 };
        let pshield = if self.hero.casting.psychic_shield_active(self.minutes) { 3 } else { 0 };
        let rage_pen = if self.hero.raging_rounds > 0 { 2 } else { 0 };
        let fat_pen = if self.has_feature(Feature::Tireless) {
            self.fatigue / 2
        } else {
            self.fatigue
        };
        10 + self.combat_base()
            + self.scores()[1]
            + canny
            + small
            + self.hero.shield
            + dodge
            + ward.max(pshield)
            + self.training[1] / 2
            - rage_pen
            - self.health.penalty()
            - fat_pen
    }

    pub fn initiative_bonus(&self) -> i32 {
        let imp = i32::from(self.has_feature(Feature::ImprovedInitiative)) * 4;
        let seize = i32::from(self.has_feature(Feature::SeizeInitiative)) * 4;
        let qd = i32::from(self.has_feature(Feature::QuickDraw)) * 2;
        let sense = i32::from(self.has_feature(Feature::SenseMinds)) * 4;
        self.scores()[1] + imp + seize + qd + sense
    }

    pub fn attack(&self) -> i32 {
        let small = if self.hero.background.is_small() { 1 } else { 0 };
        let abil = match self.hero.path {
            PathId::Fighter | PathId::Defender | PathId::Barbarian | PathId::BellKnight => {
                self.scores()[0].max(self.scores()[1])
            }
            PathId::Cleric => self.scores()[0].max(self.scores()[4]),
            PathId::Psion | PathId::Bard => self.scores()[1].max(self.scores()[5]),
            PathId::Wizard | PathId::Ranger | PathId::Thief | PathId::Assassin => self.scores()[1],
        };
        let focus = i32::from(self.has_feature(Feature::AttackFocus))
            + i32::from(self.has_feature(Feature::GreaterAttackFocus));
        let archery = i32::from(self.has_feature(Feature::PointBlankShot))
            + i32::from(self.has_feature(Feature::FarShot))
            + i32::from(self.has_feature(Feature::PreciseShot) && !self.foes.is_empty());
        let fav = self.feature_count(Feature::FavoredOpponent);
        let sup_wpn = if self.hero.casting.weapon_active(self.minutes)
            && self.knows_power(PowerId::SupernaturalWeapon)
        {
            2
        } else {
            0
        };
        let fat_pen = if self.has_feature(Feature::Tireless) {
            self.fatigue / 2
        } else {
            self.fatigue
        };
        self.combat_base()
            + abil
            + small
            + focus
            + archery
            + fav
            + sup_wpn
            + self.hero.inspire_bonus
            + self.weapon / 2
            + (self.training[0] + 2) / 3
            - self.health.penalty()
            - fat_pen
    }

    pub fn melee_damage(&self) -> i32 {
        let spec = i32::from(self.has_feature(Feature::AttackSpecialization))
            + i32::from(self.has_feature(Feature::GreaterAttackSpecialization));
        let elem = if self.hero.casting.weapon_active(self.minutes) {
            if self.knows_power(PowerId::SupernaturalWeapon) { 3 } else { 2 }
        } else {
            0
        };
        let psi_wpn = if self.hero.casting.psychic_weapon_active(self.minutes) { 3 } else { 0 };
        let fav = self.feature_count(Feature::FavoredOpponent);
        let pbs = i32::from(self.has_feature(Feature::PointBlankShot));
        let str_or_finesse = match self.hero.path {
            PathId::Thief | PathId::Assassin | PathId::Ranger => {
                self.scores()[0].max(self.scores()[1] / 2)
            }
            PathId::Psion | PathId::Bard => self.scores()[0].max(self.scores()[5] / 2),
            _ => self.scores()[0],
        };
        self.hero.path.base_weapon_damage()
            + str_or_finesse
            + self.weapon
            + spec
            + elem.max(psi_wpn)
            + fav
            + pbs
            + self.hero.inspire_bonus
            + self.training[0] / 3
    }

    pub fn crit_threat(&self) -> i32 {
        let base = self.hero.path.base_crit_threat();
        if self.has_feature(Feature::ImprovedCritical) {
            21 - (21 - base) * 2
        } else {
            base
        }
    }

    pub fn crit_damage_bonus(&self) -> i32 {
        self.hero.path.base_crit_bonus()
    }

    pub fn max_conviction(&self) -> i32 {
        3 + (self.level - 1) / 2 + i32::from(self.has_feature(Feature::Dedicated))
    }

    /// True20 Revised Ch. 1 Role Reputation: Adept & Expert start at +1 (`1 + level / 4`);
    /// Warrior starts at +0 (`(level + 1) / 4`).
    pub fn reputation(&self) -> i32 {
        let role_rep = if matches!(self.role(), Role::Adept | Role::Expert) {
            1 + self.level / 4
        } else {
            (self.level + 1) / 4
        };
        role_rep + self.hero.reputation + (self.bells as i32 / 4)
    }

    pub fn town_peace_unlocked(&self) -> bool {
        self.hero.town_threat <= 2 || self.reputation() >= 5
    }

    pub fn tier(&self, i: usize) -> i32 {
        [
            self.weapon,
            self.hero.boots,
            self.hero.ring,
            self.armor,
            self.hero.shield,
            self.cloak,
        ][i]
    }

    fn item(&self, i: usize, t: usize) -> &'static str {
        if self.hero.path.uses_arcane_kit() && (3..=4).contains(&i) {
            WIZARD_ARMOR[i - 3][t]
        } else if i == 0 {
            let row = match self.hero.path {
                PathId::Wizard => 6,
                PathId::Cleric => 7,
                PathId::Thief | PathId::Assassin => 8,
                PathId::Barbarian => 9,
                PathId::BellKnight => 10,
                PathId::Ranger => 11,
                PathId::Psion => 12,
                PathId::Bard => 13,
                PathId::Fighter | PathId::Defender => 0,
            };
            KIT[row][t]
        } else {
            KIT[i][t]
        }
    }

    pub fn price(&self, i: usize) -> i32 {
        let raw = [12, 7, 11, 14, 10, 9][i] * [1, 3, 7, 15, 0][self.tier(i) as usize]
            + (self.bells as i32 / 4) * 2;
        let garrick_discount = self
            .hero
            .residents
            .iter()
            .find(|r| r.id == ResidentId::Garrick)
            .is_some_and(|r| r.discount || r.attitude >= Attitude::Friendly);
        let pct = match (garrick_discount, self.town_peace_unlocked()) {
            (true, true) => 75,
            (true, false) => 85,
            (false, true) => 90,
            (false, false) => 100,
        };
        if pct < 100 && raw > 3 {
            (raw * pct) / 100
        } else {
            raw
        }
    }

    pub fn upgrade(&mut self, i: usize) -> String {
        match i {
            0 => self.weapon += 1,
            1 => self.hero.boots += 1,
            2 => self.hero.ring += 1,
            3 => self.armor += 1,
            4 => self.hero.shield += 1,
            _ => self.cloak += 1,
        };
        self.item(i, self.tier(i) as usize).into()
    }

    pub fn buy(&mut self, i: usize) -> String {
        if self.tier(i) >= 4 {
            return text("Thou hast the finest one already.");
        }
        let price = self.price(i);
        if self.silver < price {
            return text("Alas, thou dost need more silver. Check the bank.");
        }
        self.silver -= price;
        format!("Bought {} for {price} silver!", self.upgrade(i))
    }

    pub fn resident_mut(&mut self, id: ResidentId) -> &mut ResidentState {
        if !self.hero.residents.iter().any(|r| r.id == id) {
            self.hero.residents.push(ResidentState {
                id,
                attitude: id.default_attitude(),
                met: false,
                talked_today: false,
                discount: false,
            });
        }
        self.hero
            .residents
            .iter_mut()
            .find(|r| r.id == id)
            .unwrap()
    }

    pub fn award_nature(&mut self, virtue: Option<Virtue>, vice: Option<Vice>, occ_id: &str) -> Option<String> {
        let claim_key = format!("nature:{occ_id}");
        if self.hero.resolved_scenes.contains(&claim_key) {
            return None;
        }
        let matched = virtue.is_some_and(|v| v == self.hero.virtue)
            || vice.is_some_and(|v| v == self.hero.vice);
        if !matched {
            return None;
        }
        self.hero.resolved_scenes.push(claim_key);
        let cap = self.max_conviction();
        if self.conviction < cap {
            self.conviction += 1;
            Some(format!(
                "Nature honored ({}) • +1 Conviction ({}/{cap}).",
                if virtue.is_some_and(|v| v == self.hero.virtue) {
                    self.hero.virtue.name()
                } else {
                    self.hero.vice.name()
                },
                self.conviction
            ))
        } else {
            Some("Nature honored (Conviction already full).".into())
        }
    }

    pub fn push_roll(&mut self, rec: RollRecord) {
        self.log.push(rec.summary());
        self.hero.rolls.push(rec);
        if self.hero.rolls.len() > 24 {
            self.hero.rolls.drain(..self.hero.rolls.len() - 24);
        }
    }

    pub fn turn_par_medal(&self) -> &'static str {
        if self.turn <= 450 {
            "Gold Bell-Runner"
        } else if self.turn <= 750 {
            "Silver Watch-Bearer"
        } else {
            "Bronze Thaw-Bringer"
        }
    }

    pub fn sheet(&self) -> Value {
        let a = self.scores();
        let gear: Vec<_> = (0..6)
            .map(|i| {
                let t = self.tier(i) as usize;
                json!({
                    "id": KEYS[i],
                    "tier": t,
                    "name": self.item(i, t),
                    "next": self.item(i, (t + 1).min(4)),
                    "price": self.price(i)
                })
            })
            .collect();
        let feats: Vec<_> = self
            .features()
            .into_iter()
            .map(|f| json!({"name": f.name(), "summary": f.summary(), "is_power": f.is_power()}))
            .collect();
        let role_feats: Vec<_> = self.features().into_iter().map(|f| f.name()).collect();
        let known_list = self.known_skills();
        let skills: Vec<_> = ALL_SKILLS
            .into_iter()
            .filter(|s| known_list.contains(s) || self.expertise_active_for(*s))
            .map(|s| json!([s.name(), self.skill_ranks(s), self.skill_total(s), s.use_summary(), s.id()]))
            .collect();
        let all_skills: Vec<_> = ALL_SKILLS
            .into_iter()
            .map(|s| {
                json!({
                    "id": s.id(),
                    "name": s.name(),
                    "ranks": self.skill_ranks(s),
                    "total": self.skill_total(s),
                    "trained": known_list.contains(&s),
                    "usable": self.can_use_skill(s),
                    "use": s.use_summary()
                })
            })
            .collect();
        let powers: Vec<_> = self
            .known_powers()
            .into_iter()
            .map(|p| {
                json!({
                    "id": p.id(),
                    "name": p.name(),
                    "bonus": self.power_bonus(p),
                    "dc": self.power_save_dc(),
                    "fatigue_dc": self.hero.casting.fatigue_dc(self.level, p, self.minutes),
                    "combat": p.combat_usable(),
                    "field": p.field_usable(),
                    "aoe": p.is_aoe(),
                    "summary": p.feature().summary(),
                })
            })
            .collect();
        let next_lv = (self.level + 1).min(20);
        let next_unlock = if self.level < 20 {
            self.hero.path.level_schedule()[(self.level - 1) as usize].name()
        } else {
            "Max Level!"
        };
        let milestone_fork = if self.level < 20 {
            self.hero.path.milestone_options(next_lv).map(|(a, b)| {
                json!([
                    {"name": a.name(), "summary": a.summary()},
                    {"name": b.name(), "summary": b.summary()}
                ])
            })
        } else {
            None
        };
        let mut casting_copy = self.hero.casting.clone();
        casting_copy.check_abstinence(self.minutes);
        let residents: Vec<_> = self
            .hero
            .residents
            .iter()
            .map(|r| {
                json!({
                    "id": r.id.id(),
                    "name": r.id.name(),
                    "title": r.id.role_title(),
                    "attitude": r.attitude.name(),
                    "attitude_rank": r.attitude as i32,
                    "met": r.met,
                    "tile": r.id.tile().to_string(),
                })
            })
            .collect();
        let codex: Vec<_> = rules::SPECIES
            .iter()
            .enumerate()
            .map(|(idx, sp)| {
                let seen = self.hero.seen_species.contains(&idx);
                let assessed = self.hero.assessed_species.contains(&idx);
                let mut level_rows = Vec::new();
                let start_lv = sp.base_level.max(1);
                let max_lv = if idx >= 19 { (start_lv + 8).min(20) } else { 20 };
                for lv in start_lv..=max_lv {
                    let keeper = idx == 0 && lv == 20;
                    let sample = rules::Foe::spawn(idx, lv, keeper);
                    level_rows.push(json!({
                        "level": lv,
                        "title": if keeper { "The Last Kobold" } else { sp.name },
                        "attack": sample.attack,
                        "defense": sample.defense,
                        "toughness": sample.toughness,
                        "damage": sample.damage,
                        "fort": sample.fort,
                        "reflex": sample.reflex,
                        "will": sample.will,
                    }));
                }
                json!({
                    "kind": idx,
                    "name": sp.name,
                    "seen": seen,
                    "assessed": assessed,
                    "urban": idx >= 19,
                    "base_level": sp.base_level,
                    "max_level": max_lv,
                    "intelligent": sp.intelligent,
                    "attitude": sp.default_attitude.name(),
                    "trait": sp.primary_trait.name(),
                    "lore": sp.lore_note,
                    "fort": if assessed { json!(sp.fort_mod) } else { json!("?") },
                    "reflex": if assessed { json!(sp.ref_mod) } else { json!("?") },
                    "will": if assessed { json!(sp.will_mod) } else { json!("?") },
                    "levels": level_rows,
                })
            })
            .collect();
        let breakdowns = json!({
            "attack": format!("Combat {:+} + Abil + Focus + Gear − Fatigue/Injuries = {:+}", self.combat_base(), self.attack()),
            "defense": format!("10 + Combat {:+} + DEX {:+} + Shield {} + Dodge {} − Fatigue/Injuries = {}", self.combat_base(), a[1], self.hero.shield, self.feature_count(Feature::DodgeFocus), self.defence()),
            "toughness": format!("CON {:+} + Armor {} + Tough {} + DefRoll {} = {:+}", a[2], self.armor * 2, self.feature_count(Feature::Tough), self.feature_count(Feature::DefensiveRoll), self.tough()),
            "fatigue": format!("Fatigue {}/4 • Casting strain +{}", self.fatigue, casting_copy.strain),
        });
        json!({
            "path": self.hero.path.id(),
            "path_name": self.hero.path.name(),
            "role": self.role().name(),
            "core_ability": self.role().core_ability_name(),
            "core_ability_desc": self.role().core_ability_desc(),
            "background": self.hero.background.name(),
            "background_id": self.hero.background.id(),
            "background_traits": self.hero.background.trait_summary(),
            "virtue": self.hero.virtue.name(),
            "vice": self.hero.vice.name(),
            "ironbell": self.hero.ironbell,
            "abilities": a,
            "feat": FEATS[self.hero.feat],
            "role_feats": role_feats,
            "features": feats,
            "next_unlock": next_unlock,
            "milestone_fork": milestone_fork,
            "skills": skills,
            "all_skills": all_skills,
            "powers": powers,
            "consumables": self.hero.consumables,
            "strain": casting_copy.strain,
            "raging": self.hero.raging_rounds,
            "inspire": self.hero.inspire_bonus,
            "smite": self.hero.smite_primed,
            "town_threat": self.hero.town_threat,
            "town_peace": self.town_peace_unlocked(),
            "medal": self.turn_par_medal(),
            "expertise": self.hero.expertise_skill.filter(|_| self.hero.expertise_until > self.minutes).map(|s| s.name()),
            "improved_next": self.hero.improved_next,
            "base": self.combat_base(),
            "fort": self.fort(),
            "reflex": self.reflex(),
            "will": self.will(),
            "melee_damage": self.melee_damage(),
            "crit_threat": self.crit_threat(),
            "reputation": self.reputation(),
            "wealth": self.wealth_score(),
            "rate": self.rate(),
            "interest_next": (self.bank as i64 * self.rate() + self.hero.pennies) / 10000,
            "gear": gear,
            "conviction": self.max_conviction(),
            "express": self.express(),
            "need": self.hunt_goal(),
            "residents": residents,
            "codex": codex,
            "rolls": self.hero.rolls.iter().rev().take(12).cloned().collect::<Vec<_>>(),
            "breakdowns": breakdowns,
        })
    }

    pub fn express(&self) -> bool {
        self.depth == 1
            || (self.depth > 0 && self.depth % 5 == 0 && self.tile() == 'L')
            || (self.depth >= 10 && self.town_peace_unlocked() && self.tile() == 'L')
    }

    pub fn ascend(&mut self) -> String {
        let dest = if self.express() { 0 } else { self.depth - 1 };
        self.clock(10);
        self.arrive(dest);
        if dest == 0 {
            return text("Huzzah, fresh air! North through Market Square to the Shrine.");
        }
        self.pos = find(self.map(), 'L');
        self.prev = self.pos;
        self.discover();
        format!("One floor up. The chain stops at {}.", TITLES[dest])
    }

    pub fn hunt_goal(&self) -> u32 {
        if self.level == 1 || self.level >= 20 {
            0
        } else {
            1 + (self.level as u32 - 2) / 6
        }
    }

    pub fn begin_duel(&mut self, mut primary: Foe, companions: Vec<Foe>) {
        let kind = primary.kind;
        self.record_seen(kind);
        for c in &companions {
            self.record_seen(c.kind);
        }
        // True20 Initiative & Surprise Check!
        let spot_roll = self.roll();
        let spot_mod = self.skill_total(SkillId::Notice).max(self.skill_total(SkillId::SenseMotive));
        let spot_dc = 12 + primary.level / 2;
        let hero_init = self.roll() + self.initiative_bonus();
        let foe_init = self.roll() + primary.spec().agility_size.max(0) + primary.level / 4;
        let mut surprise = "none".to_string();
        let mut note = format!("Init Thee {hero_init} vs Foe {foe_init}");
        if self.journey.omen || spot_roll + spot_mod >= spot_dc {
            primary.flat_footed = true;
            surprise = "hero".into();
            note = format!("SURPRISE! (Notice {}+{} vs {}) • Init {hero_init} vs {foe_init}", spot_roll, spot_mod, spot_dc);
            self.push_roll(RollRecord::new(
                "Notice Ambush",
                spot_roll,
                spot_mod,
                spot_dc,
                true,
                "Surprise! Foe Flat-footed",
                format!("Notice/SenseMotive {spot_mod:+}"),
            ));
        } else if hero_init < foe_init && !self.has_feature(Feature::UncannyDodge) && !self.has_feature(Feature::SenseMinds) && spot_roll <= 3 {
            surprise = "foe".into();
            note = format!("AMBUSHED! Foe goes first • Init {hero_init} vs {foe_init}");
        } else if hero_init >= foe_init {
            note = format!("Thou goest first! (Initiative {hero_init} vs {foe_init})");
        }
        self.hero.duel_round = 0;
        self.hero.setup_bonus = 0;
        self.hero.inspire_bonus = 0;
        self.hero.raging_rounds = 0;
        self.hero.rage_fatigued = false;
        self.hero.smite_primed = false;
        self.hero.initiative = InitiativeInfo {
            hero_roll: hero_init,
            foe_roll: foe_init,
            surprise,
            note,
        };
        self.foe = Some(primary);
        self.foes = companions;
    }

    pub fn patrol(&mut self, wait: bool) -> Option<String> {
        if self.depth == 0
            || (!matches!(self.tile(), '.' | 'J' | 'O' | 'C' | 'K')
                && !(wait && self.tile() == 'S'))
        {
            return None;
        }
        let d = self.depth as i32;
        let danger_step = if wait {
            3
        } else if self.has_feature(Feature::Trackless) {
            i32::from(self.turn % 2 == 0)
        } else {
            1
        };
        self.hero.danger += danger_step;
        let threat = self.hero.danger;
        if threat < 4 || (threat < 13 && self.roll() > 1 + (threat - 3) / 2 + d / 8) {
            return None;
        }
        self.hero.danger = 0;
        self.hero.patrols += 1;

        // Recurring Dungeon Characters & Multi-Dimensional Vignettes!
        if !wait {
            if let Some(recurring) = crate::social::recurring_dungeon_scene(
                self.depth,
                self.hero.kestrel_stage,
                self.hero.kestrel_ally,
            ) {
                if !self.hero.resolved_scenes.contains(&recurring.id) {
                    let title = recurring.title.clone();
                    self.hero.active_scene = Some(recurring);
                    self.menu = "Scene".into();
                    return Some(format!("Hark! A familiar shape ahead — {title}."));
                }
            }
            if self.hero.patrols % 4 == 2 {
                let variant = (self.depth + self.hero.patrols as usize) % 5;
                let scene = crate::social::dungeon_social_scene(self.depth, variant);
                if !self.hero.resolved_scenes.contains(&scene.id) {
                    let title = scene.title.clone();
                    self.hero.active_scene = Some(scene);
                    self.menu = "Scene".into();
                    return Some(format!("Hark! A voice in the hall — {title}."));
                }
            }
        }

        let level = (d - 1 + (self.roll() / 8) - i32::from(d > 3)).clamp(1, 19);
        let species = rules::roster(level, d);
        let roll = (self.roll() - 1) * 20 + self.roll() - 1;
        let kind = species[roll as usize % species.len()];
        let primary = Foe::spawn(kind, level, false);
        // Pack encounters on Floors 3+ (2 foes when low-tier critters or every 3rd patrol) so AoE & target switching shine!
        let mut pack = Vec::new();
        if !wait && d >= 3 && (matches!(kind, 0 | 1 | 15 | 16 | 17 | 18) || self.hero.patrols % 3 == 0) {
            pack.push(Foe::spawn(kind, (level - 1).max(1), false));
        }
        self.begin_duel(primary, pack);
        Some(text(if self.foes.is_empty() {
            "Boots on stone. Something hath found thee!"
        } else {
            "Echoing steps — a whole pack comes!"
        }))
    }

    pub fn treasure(&mut self) -> String {
        let d = self.depth;
        if self.hero.finds[d] {
            return text("Only dust is left. Expensive dust.");
        }
        self.hero.finds[d] = true;
        let n = (d - 1) % 6;
        let (relic, line) = RELICS[d - 1];
        let boon = match n {
            0 => {
                let p = find(self.map(), 'B');
                if !self.floors[d].seen.contains(&p) {
                    self.floors[d].seen.push(p)
                }
                "Bell marked on thy map."
            }
            1 => {
                self.warm();
                self.hero.consumables.warming_draught += 1;
                "Cold cleared + 1 Warming Draught."
            }
            2 => {
                self.journey.omen = true;
                self.hero.consumables.smoke_bomb += 1;
                "Next foe exposed + 1 Smoke Bomb."
            }
            3 => {
                self.health.recover();
                self.bandages += 1;
                "One injury healed. +1 bandage."
            }
            4 => {
                self.journey.guard = true;
                self.hero.consumables.alchemists_fire += 1;
                "Next Defense blessed + 1 Alchemist's Fire."
            }
            _ => {
                self.fatigue = 0;
                self.hero.consumables.antitoxin += 1;
                "Fatigue cleared + 1 Antitoxin."
            }
        };
        self.hero.relics.push(relic.into());
        let result = if self.tier(n) < (1 + (d as i32 - 1) / 5) {
            format!("Equipped {}.", self.upgrade(n))
        } else {
            self.silver += 12 + d as i32;
            self.conviction = (self.conviction + 1).min(self.max_conviction() + 2);
            format!("+{} silver. +1 Conviction.", 12 + d)
        };
        self.menu = "Treasure".into();
        format!("{relic}\n{line}\n{result} {boon}")
    }
}

#[test]
fn a_partial_build_can_only_be_previewed() {
    for invalid in [
        "6,0,0,0,0,0,0,0",
        "0,0,0,0,0,0,6,0",
        "0,0,0,0,0,0,0,3",
        "5,1,1,1,0,0,0,0",
        "-1,0,0,0,0,0,0,0",
    ] {
        assert!(Hero::draft(true, invalid).is_none());
    }
    let mut game = Game::new("Test".into(), true, 0, 1);
    game.hero = Hero::draft(true, "0,0,0,0,0,1,1,0").unwrap();
    assert_eq!(game.wealth_score(), 10);
    assert_eq!(game.rate(), 89);
    assert!(!game.valid());
    assert!(Hero::custom(true, "0,0,0,0,0,1,1,0").is_none());
    assert!(Hero::custom(true, "0,0,0,0,5,1,1,0").is_some());
}
