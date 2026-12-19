use serde::{Deserialize, Serialize};

/// Structured die roll entry so the UI can show both a crisp live ticker
/// and a full True20 modifier breakdown on request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RollRecord {
    pub label: String,
    pub die: i32,
    pub modifier: i32,
    pub total: i32,
    pub dc: i32,
    pub success: bool,
    pub outcome: String,
    pub breakdown: String,
}

impl RollRecord {
    pub fn new(
        label: impl Into<String>,
        die: i32,
        modifier: i32,
        dc: i32,
        success: bool,
        outcome: impl Into<String>,
        breakdown: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            die,
            modifier,
            total: die + modifier,
            dc,
            success,
            outcome: outcome.into(),
            breakdown: breakdown.into(),
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{}: d20({}){}={} vs {} • {}",
            self.label,
            self.die,
            if self.modifier >= 0 {
                format!("+{}", self.modifier)
            } else {
                format!("{}", self.modifier)
            },
            self.total,
            self.dc,
            self.outcome
        )
    }
}

/// Authentic True20 Attitude scale (Core Chapter 2 — Diplomacy & Social Interactions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attitude {
    Hostile = 0,
    Unfriendly = 1,
    Indifferent = 2,
    Friendly = 3,
    Helpful = 4,
}

impl Default for Attitude {
    fn default() -> Self {
        Attitude::Indifferent
    }
}

impl Attitude {
    pub fn name(self) -> &'static str {
        match self {
            Attitude::Hostile => "Hostile",
            Attitude::Unfriendly => "Unfriendly",
            Attitude::Indifferent => "Indifferent",
            Attitude::Friendly => "Friendly",
            Attitude::Helpful => "Helpful",
        }
    }

    pub fn shift(self, delta: i32) -> Self {
        let v = (self as i32 + delta).clamp(0, 4);
        match v {
            0 => Attitude::Hostile,
            1 => Attitude::Unfriendly,
            2 => Attitude::Indifferent,
            3 => Attitude::Friendly,
            _ => Attitude::Helpful,
        }
    }

    /// True20 Diplomacy DC to shift attitude up one step (Core Ch. 2).
    pub fn improve_dc(self) -> i32 {
        match self {
            Attitude::Hostile => 20,
            Attitude::Unfriendly => 15,
            Attitude::Indifferent => 15,
            Attitude::Friendly => 20,
            Attitude::Helpful => 25,
        }
    }
}

/// True20 Two-Track Damage Condition Tracker (Lethal + Nonlethal + Stunned/Stabilized).
#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Damage {
    // Lethal track
    pub hurt: i32,
    pub wounds: i32,
    pub disabled: bool,
    pub dying: bool,
    pub stabilized: bool,
    // Nonlethal track
    pub bruised: i32,
    pub dazed: bool,
    pub staggered: bool,
    pub unconscious: bool,
    // Transient 1-round stun from taking a fresh wound
    pub stunned: bool,
}

impl Damage {
    pub fn is_sound(&self) -> bool {
        self.hurt == 0
            && self.wounds == 0
            && !self.disabled
            && !self.dying
            && self.bruised == 0
            && !self.dazed
            && !self.staggered
            && !self.unconscious
    }

    pub fn label(&self) -> String {
        if self.dying {
            if self.stabilized {
                "Dying (Stable)".into()
            } else {
                "Dying".into()
            }
        } else if self.unconscious {
            "Unconscious".into()
        } else if self.disabled {
            "Disabled".into()
        } else if self.staggered {
            "Staggered".into()
        } else if self.wounds > 0 {
            if self.bruised > 0 {
                format!(
                    "Wounded {} / Hurt {} / Bruised {}",
                    self.wounds, self.hurt, self.bruised
                )
            } else {
                format!("Wounded {} / Hurt {}", self.wounds, self.hurt)
            }
        } else if self.hurt > 0 {
            if self.bruised > 0 {
                format!("Hurt {} / Bruised {}", self.hurt, self.bruised)
            } else {
                format!("Hurt {}", self.hurt)
            }
        } else if self.bruised > 0 {
            format!("Bruised {}", self.bruised)
        } else {
            "Hale".into()
        }
    }

    /// True20 condition penalty to attacks/checks/defense from injuries.
    pub fn penalty(&self) -> i32 {
        if self.disabled || self.staggered {
            4
        } else if self.wounds > 0 {
            2
        } else {
            0
        }
    }

        /// Cumulative Toughness penalty from accumulated injuries (Core Ch. 6).
    pub fn toughness_penalty(&self, lethal: bool) -> i32 {
        if lethal {
            self.hurt + self.wounds
        } else {
            self.bruised + self.wounds
        }
    }

    /// Lethal Toughness save (True20 Revised Ch. 6: DC 15 + Damage).
    /// Miss by 1-4: Hurt (+1)
    /// Miss by 5-9: Wounded (+1) + Stunned (1 round)
    /// Miss by 10-14: Disabled (or Dying if already Disabled)
    /// Miss by 15+: Dying
    pub fn save(&mut self, roll: i32, bonus: i32, damage: i32) -> String {
        self.save_detailed(roll, bonus, damage, true).0
    }

    pub fn save_detailed(
        &mut self,
        roll: i32,
        bonus: i32,
        damage: i32,
        lethal: bool,
    ) -> (String, RollRecord) {
        let dc = 15 + damage;
        let inj_pen = self.toughness_penalty(lethal);
        let modifier = bonus - inj_pen;
        let mut miss = dc - roll - modifier;
        // True20: Natural 20 caps catastrophic failure (cannot immediately become Disabled/Dying on a 20).
        if roll == 20 {
            miss = miss.min(9);
        }
        let outcome = if miss <= 0 {
            "Saved".to_owned()
        } else if lethal {
            // True20 Revised Ch. 6 Collateral Damage: lethal hits also mark the matching nonlethal step.
            if miss >= 15 || (miss >= 10 && self.disabled) {
                self.dying = true;
                self.unconscious = true;
                self.stabilized = false;
            } else if miss >= 10 {
                self.disabled = true;
                self.staggered = true;
            } else if miss >= 5 {
                self.wounds += 1;
                self.stunned = true;
                self.dazed = true;
            } else {
                self.hurt += 1;
                self.bruised += 1;
            }
            self.label()
        } else {
            if miss >= 15 || (miss >= 10 && self.staggered) {
                self.unconscious = true;
            } else if miss >= 10 {
                self.staggered = true;
            } else if miss >= 5 {
                self.bruised += 1;
                self.dazed = true;
            } else {
                self.bruised += 1;
            }
            self.label()
        };
        let label = if lethal {
            "Toughness (Lethal)"
        } else {
            "Toughness (Nonlethal)"
        };
        let breakdown = format!("Base {bonus:+} − Injuries {inj_pen}");
        let rec = RollRecord::new(label, roll, modifier, dc, miss <= 0, outcome.clone(), breakdown);
        let text = format!(
            "Toughness {roll}{modifier:+} vs {dc}   {}",
            if miss <= 0 { "saved" } else { &outcome }
        );
        (text, rec)
    }

    /// Warrior Determination (Core Ch. 1): immediately clears ALL Bruised & Hurt conditions.
    pub fn determination(&mut self) -> bool {
        if self.bruised == 0 && self.hurt == 0 {
            return false;
        }
        self.bruised = 0;
        self.hurt = 0;
        true
    }

    /// Standard step recovery (bandages / Medicine / Cure / rest).
    pub fn recover(&mut self) {
        if self.dying {
            self.dying = false;
            self.stabilized = false;
            self.disabled = true;
        } else if self.unconscious {
            self.unconscious = false;
            self.staggered = true;
        } else if self.disabled {
            self.disabled = false;
            self.staggered = false;
            self.wounds = self.wounds.max(1);
        } else if self.staggered {
            self.staggered = false;
        } else if self.wounds > 0 {
            self.wounds -= 1;
        } else if self.hurt > 0 {
            self.hurt = (self.hurt - 2).max(0);
        } else {
            self.bruised = (self.bruised - 2).max(0);
        }
    }

    pub fn clear_round_stuns(&mut self) {
        self.stunned = false;
        self.dazed = false;
    }
}

pub fn hits(face: i32, attack: i32, defense: i32) -> bool {
    face == 20 || (face != 1 && face + attack >= defense)
}

/// Official True20 Revised Fatigue track names (Core Ch. 6: Winded / Fatigued / Exhausted / Unconscious).
pub fn fatigue_label(level: i32) -> &'static str {
    match level {
        ..=0 => "Fresh",
        1 => "Winded",
        2 => "Fatigued",
        3 => "Exhausted",
        _ => "Unconscious",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraitKind {
    Cutpurse,
    Gnaw,
    Dread,
    Crush,
    RegenFireHalted,
    FrostBreath,
    Paralysis,
    Poison,
    Fascinate,
    VampireGaze,
    UncannyDodge,
    CrownedVeteran,
    UrbanMugger,
    WatchGuard,
}

impl TraitKind {
    pub fn name(self) -> &'static str {
        match self {
            TraitKind::Cutpurse => "Cutpurse",
            TraitKind::Gnaw => "Gnaw",
            TraitKind::Dread => "Dread",
            TraitKind::Crush => "Crushing Blow",
            TraitKind::RegenFireHalted => "Regrowth (fire stops it)",
            TraitKind::FrostBreath => "Frostfire Breath (Reflex)",
            TraitKind::Paralysis => "Ghoul Paralysis (Fortitude)",
            TraitKind::Poison => "Venom Bite (Fortitude)",
            TraitKind::Fascinate => "Captivating Song (Will)",
            TraitKind::VampireGaze => "Dominating Gaze (Will)",
            TraitKind::UncannyDodge => "Uncanny Dodge",
            TraitKind::CrownedVeteran => "Bell-Crown Veteran",
            TraitKind::UrbanMugger => "Alley Ambush",
            TraitKind::WatchGuard => "Watch Halt",
        }
    }
}

/// True20 Bestiary species profile (19 dungeon species + 4 Hearthcross urban profiles = 23).
pub struct SpeciesSpec {
    pub name: &'static str,
    pub base_level: i32,
    pub base_combat: i32,
    /// Size + DEX modifier to Attack/Defense (Small +1, Large -1)
    pub agility_size: i32,
    pub dodge: i32,
    pub hide: i32,
    pub weapon: i32,
    pub fort_mod: i32,
    pub ref_mod: i32,
    pub will_mod: i32,
    pub intelligent: bool,
    pub default_attitude: Attitude,
    pub primary_trait: TraitKind,
    pub lore_note: &'static str,
}

pub const SPECIES: [SpeciesSpec; 23] = [
    // 0: Kobold (Bestiary Ch. 2 — Small Warrior 1, Dodge Focus, spear, Will -1)
    SpeciesSpec {
        name: "Kobold",
        base_level: 1,
        base_combat: 1,
        agility_size: 2,
        dodge: 1,
        hide: 1,
        weapon: 2,
        fort_mod: 2,
        ref_mod: 1,
        will_mod: -1,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::Cutpurse,
        lore_note: "Tiny tunnel spearman. Watch thy purse!",
    },
    // 1: Goblin (Core Ch. 8 — Small Warrior 1)
    SpeciesSpec {
        name: "Goblin",
        base_level: 1,
        base_combat: 1,
        agility_size: 1,
        dodge: 0,
        hide: 1,
        weapon: 2,
        fort_mod: 2,
        ref_mod: 1,
        will_mod: -1,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::Cutpurse,
        lore_note: "Greedy Bellworks raider. Easily scared or bribed with coin.",
    },
    // 2: Orc (Core Ch. 8 — Warrior 1)
    SpeciesSpec {
        name: "Orc",
        base_level: 1,
        base_combat: 1,
        agility_size: 0,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 3,
        ref_mod: 0,
        will_mod: -1,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Crush,
        lore_note: "Big foundry brute. Swings very hard indeed.",
    },
    // 3: Dwarf (Bestiary — Dvegar delver Warrior 1)
    SpeciesSpec {
        name: "Dwarf",
        base_level: 1,
        base_combat: 1,
        agility_size: 0,
        dodge: 0,
        hide: 3,
        weapon: 2,
        fort_mod: 4,
        ref_mod: 0,
        will_mod: 1,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::Cutpurse,
        lore_note: "Stubborn old-mint delver. Respects good craft and honest talk.",
    },
    // 4: Harpy (Core Ch. 8 — Monstrous Humanoid 7, Captivating Song)
    SpeciesSpec {
        name: "Harpy",
        base_level: 7,
        base_combat: 7,
        agility_size: 2,
        dodge: 0,
        hide: 1,
        weapon: 2,
        fort_mod: 2,
        ref_mod: 7,
        will_mod: 6,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Fascinate,
        lore_note: "Perches in cold bell-towers. Its song tests thy Will!",
    },
    // 5: Cave troll (Bestiary — Giant Humanoid 6, fire halts recovery)
    SpeciesSpec {
        name: "Cave troll",
        base_level: 6,
        base_combat: 4,
        agility_size: -1,
        dodge: 0,
        hide: 5,
        weapon: 6,
        fort_mod: 7,
        ref_mod: 1,
        will_mod: 2,
        intelligent: false,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::RegenFireHalted,
        lore_note: "Huge brute whose hide heals right back. Use fire!",
    },
    // 6: Bugbear (Bestiary — Humanoid 3)
    SpeciesSpec {
        name: "Bugbear",
        base_level: 3,
        base_combat: 2,
        agility_size: 1,
        dodge: 0,
        hide: 3,
        weapon: 4,
        fort_mod: 3,
        ref_mod: 4,
        will_mod: 1,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Crush,
        lore_note: "Sneaks in wet shadows and hits like a falling rock.",
    },
    // 7: Double (Mirror-born Warrior — Doppelganger inspired)
    SpeciesSpec {
        name: "Double",
        base_level: 1,
        base_combat: 1,
        agility_size: 1,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 2,
        ref_mod: 3,
        will_mod: 3,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::Dread,
        lore_note: "It wears thy face! Verily, Sense Motive spots the fake.",
    },
    // 8: Ghoul (Bestiary — Undead 2, Paralysis)
    SpeciesSpec {
        name: "Ghoul",
        base_level: 2,
        base_combat: 1,
        agility_size: 2,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 0,
        ref_mod: 2,
        will_mod: 5,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Paralysis,
        lore_note: "Grave prowler with freezing claws that lock thee stiff (Fortitude).",
    },
    // 9: Minotaur (Bestiary — Large Monstrous Humanoid 6, Uncanny Dodge)
    SpeciesSpec {
        name: "Minotaur",
        base_level: 6,
        base_combat: 6,
        agility_size: -1,
        dodge: 0,
        hide: 4,
        weapon: 6,
        fort_mod: 5,
        ref_mod: 5,
        will_mod: 5,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::UncannyDodge,
        lore_note: "Big bull-guard. Never Flat-footed, and it loves to charge.",
    },
    // 10: Ogre (Core Ch. 8 — Large Humanoid 5)
    SpeciesSpec {
        name: "Ogre",
        base_level: 5,
        base_combat: 3,
        agility_size: -1,
        dodge: 0,
        hide: 4,
        weapon: 6,
        fort_mod: 6,
        ref_mod: 0,
        will_mod: 1,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::Crush,
        lore_note: "Huge club, tiny brain. Easy to Bluff or bribe.",
    },
    // 11: Frost giant (Bestiary — Large Giant 14)
    SpeciesSpec {
        name: "Frost giant",
        base_level: 14,
        base_combat: 10,
        agility_size: -2,
        dodge: 0,
        hide: 7,
        weapon: 8,
        fort_mod: 14,
        ref_mod: 4,
        will_mod: 6,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Crush,
        lore_note: "Giant ice warrior with a giant ice axe. Alas.",
    },
    // 12: Vampire (Core Ch. 8 — Undead template over Warrior, Dominating Gaze)
    SpeciesSpec {
        name: "Vampire",
        base_level: 1,
        base_combat: 1,
        agility_size: 2,
        dodge: 0,
        hide: 3,
        weapon: 4,
        fort_mod: 2,
        ref_mod: 4,
        will_mod: 5,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::VampireGaze,
        lore_note: "Fancy undead lord. Light Shaping burns it; it loves a deal.",
    },
    // 13: Cinder fiend (Outsider 8)
    SpeciesSpec {
        name: "Cinder fiend",
        base_level: 8,
        base_combat: 8,
        agility_size: 2,
        dodge: 0,
        hide: 4,
        weapon: 5,
        fort_mod: 7,
        ref_mod: 8,
        will_mod: 7,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::FrostBreath,
        lore_note: "Ashy Quiet Forges fiend. Steals warmth right from the air.",
    },
    // 14: Ice dragon (Bestiary — Young Adult Dragon 15, Frost Breath)
    SpeciesSpec {
        name: "Ice dragon",
        base_level: 15,
        base_combat: 15,
        agility_size: -1,
        dodge: 0,
        hide: 7,
        weapon: 7,
        fort_mod: 13,
        ref_mod: 9,
        will_mod: 11,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::FrostBreath,
        lore_note: "Crystal beast of the deep. Duck its frostfire breath (Reflex)!",
    },
    // 15: Crypt rat (Bestiary — Small Animal 1)
    SpeciesSpec {
        name: "Crypt rat",
        base_level: 1,
        base_combat: 0,
        agility_size: 4,
        dodge: 0,
        hide: 0,
        weapon: 1,
        fort_mod: 2,
        ref_mod: 4,
        will_mod: 0,
        intelligent: false,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Gnaw,
        lore_note: "Fast tunnel rat. Eats thy rations if thou lettest it.",
    },
    // 16: Rime wolf (Bestiary — Animal 2)
    SpeciesSpec {
        name: "Rime wolf",
        base_level: 2,
        base_combat: 1,
        agility_size: 2,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 4,
        ref_mod: 5,
        will_mod: 1,
        intelligent: false,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Crush,
        lore_note: "Pale frost-hound. Lunges hard every third round.",
    },
    // 17: Bell skeleton (Bestiary — Undead 1)
    SpeciesSpec {
        name: "Bell skeleton",
        base_level: 1,
        base_combat: 0,
        agility_size: 1,
        dodge: 0,
        hide: 2,
        weapon: 2,
        fort_mod: 0,
        ref_mod: 1,
        will_mod: 2,
        intelligent: false,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Dread,
        lore_note: "Rattling bones hung with bells. No brain for mind tricks!",
    },
    // 18: Glass spider (Bestiary — Small Vermin 1, Venom)
    SpeciesSpec {
        name: "Glass spider",
        base_level: 1,
        base_combat: 0,
        agility_size: 4,
        dodge: 0,
        hide: 1,
        weapon: 1,
        fort_mod: 2,
        ref_mod: 3,
        will_mod: 0,
        intelligent: false,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Poison,
        lore_note: "See-through spider. Its poison bite tests thy Fortitude.",
    },
    // 19: Alley Cutpurse (Hearthcross Urban — Expert 1)
    SpeciesSpec {
        name: "Alley Cutpurse",
        base_level: 1,
        base_combat: 0,
        agility_size: 2,
        dodge: 1,
        hide: 1,
        weapon: 2,
        fort_mod: 1,
        ref_mod: 3,
        will_mod: 0,
        intelligent: true,
        default_attitude: Attitude::Unfriendly,
        primary_trait: TraitKind::UrbanMugger,
        lore_note: "Dark-alley pickpocket in Hearthcross. Guard thy silver!",
    },
    // 20: Street Footpad (Hearthcross Urban — Warrior 2)
    SpeciesSpec {
        name: "Street Footpad",
        base_level: 2,
        base_combat: 2,
        agility_size: 1,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 3,
        ref_mod: 2,
        will_mod: 1,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::UrbanMugger,
        lore_note: "Club-waving thug by the Frozen Canal. Wants thy coin.",
    },
    // 21: Night Watchman (Hearthcross Urban — Warrior 3)
    SpeciesSpec {
        name: "Night Watchman",
        base_level: 3,
        base_combat: 3,
        agility_size: 0,
        dodge: 1,
        hide: 3,
        weapon: 3,
        fort_mod: 4,
        ref_mod: 2,
        will_mod: 2,
        intelligent: true,
        default_attitude: Attitude::Indifferent,
        primary_trait: TraitKind::WatchGuard,
        lore_note: "Town night guard. Knocks thee out rather than slaying thee.",
    },
    // 22: Frost Cultist (Hearthcross Urban / Deep — Adept 3)
    SpeciesSpec {
        name: "Frost Cultist",
        base_level: 3,
        base_combat: 1,
        agility_size: 1,
        dodge: 0,
        hide: 2,
        weapon: 3,
        fort_mod: 1,
        ref_mod: 2,
        will_mod: 5,
        intelligent: true,
        default_attitude: Attitude::Hostile,
        primary_trait: TraitKind::Dread,
        lore_note: "Creepy whisperer who wants the twenty bells ringing forever. Fie!",
    },
];

pub fn roster(level: i32, depth: i32) -> Vec<usize> {
    (0..19)
        .filter(|&i| {
            SPECIES[i].base_level <= level
                && match i {
                    7 => depth >= 4,
                    12 => depth >= 8,
                    _ => true,
                }
        })
        .collect()
}

/// Structured initiative & surprise round state for the combat HUD.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct InitiativeInfo {
    pub hero_roll: i32,
    pub foe_roll: i32,
    pub surprise: String, // "hero", "foe", or "none"
    pub note: String,
}

impl Default for InitiativeInfo {
    fn default() -> Self {
        Self {
            hero_roll: 0,
            foe_roll: 0,
            surprise: "none".into(),
            note: String::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Foe {
    pub kind: usize,
    pub level: i32,
    pub name: String,
    pub defense: i32,
    pub attack: i32,
    pub toughness: i32,
    pub damage: i32,
    pub fort: i32,
    pub reflex: i32,
    pub will: i32,
    pub track: Damage,
    pub keeper: bool,
    pub rounds: u32,
    pub attitude: Attitude,
    pub flat_footed: bool,
    pub shaken: bool,
    pub burning: i32,
    pub fatigued: i32,
    pub assessed: bool,
    pub nonlethal_only: bool,
    pub boss_phase: u8,
    pub fascinated: bool,
}

impl Default for Foe {
    fn default() -> Self {
        Self::spawn(0, 1, false)
    }
}

impl Foe {
    pub fn new(level: i32, keeper: bool) -> Self {
        let kinds = [
            0, 1, 2, 3, 6, 5, 4, 7, 8, 9, 10, 12, 4, 11, 13, 14, 7, 12, 14, 0,
        ];
        let kind = if keeper {
            kinds[level as usize - 1]
        } else {
            (level as usize * 7) % 15
        };
        let level = if keeper { level } else { (level - 2).max(1) };
        let kind = if SPECIES[kind].base_level > level {
            1
        } else {
            kind
        };
        Self::spawn(kind, level, keeper)
    }

    pub fn spawn(kind: usize, level: i32, keeper: bool) -> Self {
        let spec = &SPECIES[kind.min(SPECIES.len() - 1)];
        let level = level.max(1);
        let combat = match kind {
            17 => level / 2,
            15 | 16 | 18 => (3 * level) / 4,
            19 => (3 * level) / 4,
            22 => level / 2,
            _ => spec.base_combat + (level - spec.base_level).max(0),
        };
        let rank = (level - 1).max(0);
        let is_last_kobold = kind == 0 && level == 20 && keeper;
        let extra_levels = (level - spec.base_level).max(0);
        Self {
            kind,
            level,
            name: if is_last_kobold {
                "The Last Kobold".into()
            } else if kind >= 19 {
                spec.name.into()
            } else {
                format!("{} {}", if keeper { "Warden" } else { "Lost" }, spec.name)
            },
            defense: 10 + spec.agility_size + combat + spec.dodge + if is_last_kobold { 2 } else { 0 },
            attack: spec.agility_size + combat,
            toughness: spec.hide + rank / 3 + if is_last_kobold { 2 } else { 0 },
            damage: spec.weapon + rank / 3 + if is_last_kobold { 2 } else { 0 },
            fort: spec.fort_mod + extra_levels / 2,
            reflex: spec.ref_mod + extra_levels / 3,
            will: spec.will_mod + extra_levels / 3,
            track: Damage::default(),
            keeper,
            rounds: 0,
            attitude: if keeper && !is_last_kobold {
                spec.default_attitude
            } else {
                spec.default_attitude
            },
            flat_footed: false,
            shaken: false,
            burning: 0,
            fatigued: 0,
            assessed: false,
            nonlethal_only: kind == 21,
            boss_phase: if keeper && matches!(level, 5 | 10 | 15 | 20) { 1 } else { 0 },
            fascinated: false,
        }
    }

    pub fn spec(&self) -> &'static SpeciesSpec {
        &SPECIES[self.kind.min(SPECIES.len() - 1)]
    }

    pub fn is_beast(&self) -> bool {
        matches!(self.kind, 15 | 16 | 18)
    }

    pub fn is_undead(&self) -> bool {
        matches!(self.kind, 8 | 12 | 17)
    }

    pub fn is_milestone_boss(&self) -> bool {
        self.keeper && matches!(self.level, 5 | 10 | 15 | 20)
    }

    pub fn effective_defense(&self, flat_footed_override: bool) -> i32 {
        let spec = self.spec();
        let ff = (self.flat_footed || flat_footed_override)
            && !matches!(spec.primary_trait, TraitKind::UncannyDodge)
            && !(self.kind == 0 && self.level == 20 && self.keeper);
        let dodge_loss = if ff {
            spec.dodge + spec.agility_size.max(0).min(3)
        } else {
            0
        };
        (self.defense - self.track.penalty() - dodge_loss - if self.shaken { 2 } else { 0 } - if self.fascinated { 2 } else { 0 }).max(5)
    }

    pub fn effective_attack(&self) -> i32 {
        self.attack - self.track.penalty() - self.fatigued - if self.shaken { 2 } else { 0 }
    }

    pub fn is_down(&self) -> bool {
        self.track.disabled || self.track.dying || self.track.unconscious
    }

    pub fn is_intelligent(&self) -> bool {
        self.spec().intelligent
    }

    pub fn trait_kind(&self) -> TraitKind {
        if self.kind == 0 && self.level == 20 && self.keeper {
            TraitKind::CrownedVeteran
        } else {
            self.spec().primary_trait
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_wounds_and_stun() {
        let mut t = Damage::default();
        t.save(10, 0, 0);
        assert!(t.stunned);
        t.clear_round_stuns();
        assert!(!t.stunned);
        t.save(10, 0, 0);
        assert_eq!((t.wounds, t.penalty(), t.disabled), (2, 2, false));
        t.save(7, 0, 0);
        assert!(t.disabled);
        t.save(11, 0, 0);
        assert!(!t.dying);
        t.save(7, 0, 0);
        assert!(t.dying);
    }

    #[test]
    fn nonlethal_track_and_determination() {
        let mut t = Damage::default();
        t.save_detailed(12, 0, 0, false); // miss 3 -> bruised 1
        assert_eq!(t.bruised, 1);
        t.save_detailed(8, 0, 0, false); // 8 - 1 = 7 vs 15 -> miss 8 -> bruised 2 + dazed
        assert_eq!((t.bruised, t.dazed), (2, true));
        t.save(14, 0, 0); // lethal miss 1 -> hurt 1
        assert_eq!(t.hurt, 1);
        assert!(t.determination());
        assert_eq!((t.bruised, t.hurt), (0, 0));
    }

    #[test]
    fn naturals() {
        assert!(!hits(1, 30, 5));
        assert!(hits(20, 0, 40));
        let mut t = Damage::default();
        t.save(20, 0, 31);
        assert_eq!(t.wounds, 1);
        assert!(!t.disabled);
    }

    #[test]
    fn thresholds() {
        for (roll, state) in [
            (16, "Hale"),
            (15, "Hurt"),
            (11, "Wounded"),
            (6, "Disabled"),
            (1, "Dying"),
        ] {
            let mut t = Damage::default();
            t.save(roll, 0, 1);
            assert!(t.label().starts_with(state), "got {}", t.label());
        }
    }

    #[test]
    fn only_kobold_keeper_20_is_last_kobold() {
        let k20 = Foe::spawn(0, 20, true);
        assert_eq!(k20.name, "The Last Kobold");
        assert_eq!(k20.trait_kind(), TraitKind::CrownedVeteran);
        let d20 = Foe::spawn(14, 20, true);
        assert_eq!(d20.name, "Warden Ice dragon");
        let lost20 = Foe::spawn(0, 20, false);
        assert_eq!(lost20.name, "Lost Kobold");
    }
}
