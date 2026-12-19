use crate::paths::{Feature, PathId, Role};
use crate::rules::RollRecord;
use serde::{Deserialize, Serialize};

/// Authentic True20 Supernatural Power catalogue (Core Ch. 4 + Fantasy Paths).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerId {
    FireShaping,
    ElementalBlast,
    LightShaping,
    SecondSight,
    Cure,
    ColdShaping,
    MindTouch,
    TruthReading,
    Ward,
    EnhanceAbility,
    ElementalWeapon,
    MoveObject,
    DrainVitality,
    // Paladin (Bell-Knight) & Ranger (Frost-Strider) Adept Powers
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
    Suggestion,
    ObjectReading,
    Scrying,
    MassSuggestion,
}

pub const ALL_POWERS: [PowerId; 39] = [
    PowerId::FireShaping,
    PowerId::ElementalBlast,
    PowerId::LightShaping,
    PowerId::SecondSight,
    PowerId::Cure,
    PowerId::ColdShaping,
    PowerId::MindTouch,
    PowerId::TruthReading,
    PowerId::Ward,
    PowerId::EnhanceAbility,
    PowerId::ElementalWeapon,
    PowerId::MoveObject,
    PowerId::DrainVitality,
    PowerId::SupernaturalWeapon,
    PowerId::GhostTouch,
    PowerId::BeastLink,
    PowerId::NatureReading,
    PowerId::SenseMinds,
    PowerId::PsychicShield,
    PowerId::PsychicWeapon,
    PowerId::MindReading,
    PowerId::Bliss,
    PowerId::PsychicBlast,
    PowerId::Calm,
    PowerId::MindOverBody,
    PowerId::Sleep,
    PowerId::Pain,
    PowerId::MindProbe,
    PowerId::PsychicTrap,
    PowerId::Dominate,
    PowerId::PsychicReflection,
    PowerId::MindShaping,
    PowerId::Severance,
    PowerId::HeartReading,
    PowerId::HeartShaping,
    PowerId::Suggestion,
    PowerId::ObjectReading,
    PowerId::Scrying,
    PowerId::MassSuggestion,
];

impl PowerId {
    pub fn id(self) -> &'static str {
        match self {
            PowerId::FireShaping => "fire_shaping",
            PowerId::ElementalBlast => "elemental_blast",
            PowerId::LightShaping => "light_shaping",
            PowerId::SecondSight => "second_sight",
            PowerId::Cure => "cure",
            PowerId::ColdShaping => "cold_shaping",
            PowerId::MindTouch => "mind_touch",
            PowerId::TruthReading => "truth_reading",
            PowerId::Ward => "ward",
            PowerId::EnhanceAbility => "enhance_ability",
            PowerId::ElementalWeapon => "elemental_weapon",
            PowerId::MoveObject => "move_object",
            PowerId::DrainVitality => "drain_vitality",
            PowerId::SupernaturalWeapon => "supernatural_weapon",
            PowerId::GhostTouch => "ghost_touch",
            PowerId::BeastLink => "beast_link",
            PowerId::NatureReading => "nature_reading",
            PowerId::SenseMinds => "sense_minds",
            PowerId::PsychicShield => "psychic_shield",
            PowerId::PsychicWeapon => "psychic_weapon",
            PowerId::MindReading => "mind_reading",
            PowerId::Bliss => "bliss",
            PowerId::PsychicBlast => "psychic_blast",
            PowerId::Calm => "calm",
            PowerId::MindOverBody => "mind_over_body",
            PowerId::Sleep => "sleep",
            PowerId::Pain => "pain",
            PowerId::MindProbe => "mind_probe",
            PowerId::PsychicTrap => "psychic_trap",
            PowerId::Dominate => "dominate",
            PowerId::PsychicReflection => "psychic_reflection",
            PowerId::MindShaping => "mind_shaping",
            PowerId::Severance => "severance",
            PowerId::HeartReading => "heart_reading",
            PowerId::HeartShaping => "heart_shaping",
            PowerId::Suggestion => "suggestion",
            PowerId::ObjectReading => "object_reading",
            PowerId::Scrying => "scrying",
            PowerId::MassSuggestion => "mass_suggestion",
        }
    }

    pub fn name(self) -> &'static str {
        self.feature().name()
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        ALL_POWERS.into_iter().find(|p| {
            p.id() == low
                || p.name().eq_ignore_ascii_case(&low)
                || (low == "fire" && *p == PowerId::FireShaping)
                || (low == "blast" && *p == PowerId::ElementalBlast)
                || (low == "light" && *p == PowerId::LightShaping)
                || (low == "sight" && *p == PowerId::SecondSight)
                || (low == "cold" && *p == PowerId::ColdShaping)
                || (low == "mind" && *p == PowerId::MindTouch)
                || (low == "truth" && *p == PowerId::TruthReading)
                || (low == "enhance" && *p == PowerId::EnhanceAbility)
                || (low == "weapon" && *p == PowerId::ElementalWeapon)
                || (low == "move" && *p == PowerId::MoveObject)
                || (low == "drain" && *p == PowerId::DrainVitality)
                || (low == "pblast" && *p == PowerId::PsychicBlast)
                || (low == "pshield" && *p == PowerId::PsychicShield)
        })
    }

    pub fn feature(self) -> Feature {
        match self {
            PowerId::FireShaping => Feature::FireShaping,
            PowerId::ElementalBlast => Feature::ElementalBlast,
            PowerId::LightShaping => Feature::LightShaping,
            PowerId::SecondSight => Feature::SecondSight,
            PowerId::Cure => Feature::Cure,
            PowerId::ColdShaping => Feature::ColdShaping,
            PowerId::MindTouch => Feature::MindTouch,
            PowerId::TruthReading => Feature::TruthReading,
            PowerId::Ward => Feature::Ward,
            PowerId::EnhanceAbility => Feature::EnhanceAbility,
            PowerId::ElementalWeapon => Feature::ElementalWeapon,
            PowerId::MoveObject => Feature::MoveObject,
            PowerId::DrainVitality => Feature::DrainVitality,
            PowerId::SupernaturalWeapon => Feature::SupernaturalWeapon,
            PowerId::GhostTouch => Feature::GhostTouch,
            PowerId::BeastLink => Feature::BeastLink,
            PowerId::NatureReading => Feature::NatureReading,
            PowerId::SenseMinds => Feature::SenseMinds,
            PowerId::PsychicShield => Feature::PsychicShield,
            PowerId::PsychicWeapon => Feature::PsychicWeapon,
            PowerId::MindReading => Feature::MindReading,
            PowerId::Bliss => Feature::Bliss,
            PowerId::PsychicBlast => Feature::PsychicBlast,
            PowerId::Calm => Feature::Calm,
            PowerId::MindOverBody => Feature::MindOverBody,
            PowerId::Sleep => Feature::Sleep,
            PowerId::Pain => Feature::Pain,
            PowerId::MindProbe => Feature::MindProbe,
            PowerId::PsychicTrap => Feature::PsychicTrap,
            PowerId::Dominate => Feature::Dominate,
            PowerId::PsychicReflection => Feature::PsychicReflection,
            PowerId::MindShaping => Feature::MindShaping,
            PowerId::Severance => Feature::Severance,
            PowerId::HeartReading => Feature::HeartReading,
            PowerId::HeartShaping => Feature::HeartShaping,
            PowerId::Suggestion => Feature::SuggestionPower,
            PowerId::ObjectReading => Feature::ObjectReading,
            PowerId::Scrying => Feature::Scrying,
            PowerId::MassSuggestion => Feature::MassSuggestion,
        }
    }

    /// True20 Revised Ch. 4: whether normal use incurs a fatigue save.
    pub fn fatiguing(self) -> bool {
        !matches!(
            self,
            PowerId::SecondSight
                | PowerId::SenseMinds
                | PowerId::HeartReading
                | PowerId::ObjectReading
                | PowerId::GhostTouch
        )
    }

    /// True if this power affects ALL standing foes in a multi-foe combat!
    pub fn is_aoe(self) -> bool {
        matches!(
            self,
            PowerId::FireShaping
                | PowerId::ColdShaping
                | PowerId::PsychicBlast
                | PowerId::MassSuggestion
        )
    }

    /// Optional higher power-specific base fatigue DC (0 means use standard 10 + ceil(level/2)).
    pub fn base_fatigue_dc(self) -> i32 {
        match self {
            PowerId::ElementalWeapon | PowerId::SupernaturalWeapon | PowerId::PsychicWeapon => 14,
            PowerId::DrainVitality | PowerId::Dominate | PowerId::Severance | PowerId::MassSuggestion => 15,
            PowerId::Cure | PowerId::PsychicBlast | PowerId::Sleep | PowerId::Pain => 12,
            _ => 0,
        }
    }

    pub fn combat_usable(self) -> bool {
        matches!(
            self,
            PowerId::FireShaping
                | PowerId::ElementalBlast
                | PowerId::LightShaping
                | PowerId::Cure
                | PowerId::ColdShaping
                | PowerId::Ward
                | PowerId::EnhanceAbility
                | PowerId::ElementalWeapon
                | PowerId::MoveObject
                | PowerId::DrainVitality
                | PowerId::SupernaturalWeapon
                | PowerId::GhostTouch
                | PowerId::BeastLink
                | PowerId::PsychicShield
                | PowerId::PsychicWeapon
                | PowerId::MindReading
                | PowerId::Bliss
                | PowerId::PsychicBlast
                | PowerId::Calm
                | PowerId::MindOverBody
                | PowerId::Sleep
                | PowerId::Pain
                | PowerId::PsychicTrap
                | PowerId::Dominate
                | PowerId::PsychicReflection
                | PowerId::MindShaping
                | PowerId::Severance
                | PowerId::HeartShaping
                | PowerId::Suggestion
                | PowerId::MassSuggestion
        )
    }

    pub fn field_usable(self) -> bool {
        matches!(
            self,
            PowerId::LightShaping
                | PowerId::SecondSight
                | PowerId::Cure
                | PowerId::Ward
                | PowerId::EnhanceAbility
                | PowerId::ElementalWeapon
                | PowerId::MindTouch
                | PowerId::TruthReading
                | PowerId::SupernaturalWeapon
                | PowerId::GhostTouch
                | PowerId::BeastLink
                | PowerId::NatureReading
                | PowerId::SenseMinds
                | PowerId::PsychicShield
                | PowerId::PsychicWeapon
                | PowerId::MindReading
                | PowerId::MindOverBody
                | PowerId::MindProbe
                | PowerId::HeartReading
                | PowerId::HeartShaping
                | PowerId::ObjectReading
                | PowerId::Scrying
        )
    }
}

/// True20 Revised Chapter 4 Casting Strain & Abstinence Tracker.
#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CastingState {
    pub strain: i32,
    pub last_fatiguing_minute: Option<u64>,
    /// Active timed supernatural buffs (expiry minute)
    pub ward_until: u64,
    pub enhance_until: u64,
    pub weapon_until: u64,
    pub mind_until: u64,
    pub psychic_shield_until: u64,
    pub psychic_weapon_until: u64,
    pub ghost_touch_until: u64,
    pub psychic_trap_active: bool,
    pub psychic_reflect_until: u64,
}

impl CastingState {
    /// True20 abstinence check: clear accumulated strain if >= 60 consecutive quiet minutes passed.
    pub fn check_abstinence(&mut self, now_minutes: u64) {
        if let Some(last) = self.last_fatiguing_minute {
            if now_minutes.saturating_sub(last) >= 60 {
                self.strain = 0;
                self.last_fatiguing_minute = None;
            }
        }
    }

    pub fn fatigue_dc(&self, level: i32, power: PowerId, now_minutes: u64) -> i32 {
        let mut copy = self.clone();
        copy.check_abstinence(now_minutes);
        let std_base = 10 + (level + 1) / 2;
        std_base.max(power.base_fatigue_dc()) + copy.strain
    }

    pub fn resolve_fatigue(
        &mut self,
        die: i32,
        will_bonus: i32,
        level: i32,
        power: PowerId,
        now_minutes: u64,
        fatigue: &mut i32,
    ) -> RollRecord {
        self.check_abstinence(now_minutes);
        let std_base = 10 + (level + 1) / 2;
        let base = std_base.max(power.base_fatigue_dc());
        let dc = base + self.strain;
        let total = die + will_bonus;
        let saved = total >= dc;
        let old_strain = self.strain;
        if !saved {
            *fatigue = (*fatigue + 1).min(4);
        }
        self.strain += 1;
        self.last_fatiguing_minute = Some(now_minutes);
        let outcome = if saved {
            format!("Saved (strain +{})", self.strain)
        } else {
            format!("Fatigued ({}/4, strain +{})", *fatigue, self.strain)
        };
        let breakdown = format!("Will {will_bonus:+} vs base {base} + strain {old_strain}");
        RollRecord::new(
            format!("{} Fatigue", power.name()),
            die,
            will_bonus,
            dc,
            saved,
            outcome,
            breakdown,
        )
    }

    pub fn talent_reset(&mut self) -> bool {
        if self.strain == 0 && self.last_fatiguing_minute.is_none() {
            return false;
        }
        self.strain = 0;
        self.last_fatiguing_minute = None;
        true
    }

    pub fn ward_active(&self, now: u64) -> bool {
        self.ward_until > now
    }

    pub fn enhance_active(&self, now: u64) -> bool {
        self.enhance_until > now
    }

    pub fn weapon_active(&self, now: u64) -> bool {
        self.weapon_until > now
    }

    pub fn mind_active(&self, now: u64) -> bool {
        self.mind_until > now
    }

    pub fn psychic_shield_active(&self, now: u64) -> bool {
        self.psychic_shield_until > now
    }

    pub fn psychic_weapon_active(&self, now: u64) -> bool {
        self.psychic_weapon_until > now
    }

    pub fn ghost_touch_active(&self, now: u64) -> bool {
        self.ghost_touch_until > now
    }

    pub fn psychic_reflect_active(&self, now: u64) -> bool {
        self.psychic_reflect_until > now
    }
}

/// True20 Revised Ch. 4 & Fantasy Paths power rank:
/// "Mixed role characters use only their adept levels, not their total levels, for determining their power rank."
pub fn effective_power_rank_for_path(path: PathId, level: i32) -> i32 {
    let (_, adept_levels, _) = path.role_levels(level);
    if adept_levels > 0 {
        adept_levels + 3
    } else {
        0
    }
}

/// True20 Adept level used for Power Save DC (`10 + ceil(adept_level / 2) + key`) and Fatigue Save base DC.
pub fn adept_level_for_path(path: PathId, level: i32) -> i32 {
    path.role_levels(level).1
}

#[allow(dead_code)]
pub fn effective_power_rank(role: Role, level: i32) -> i32 {
    match role {
        Role::Adept => level + 3,
        _ => (level / 2).max(1) + 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn true20_fatigue_abstinence_at_minutes_0_40_61_121_and_talent() {
        let mut c = CastingState::default();
        let mut fat = 0;

        let r0 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 0, &mut fat);
        assert_eq!((r0.dc, r0.success, fat, c.strain), (11, true, 0, 1));

        let r40 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 40, &mut fat);
        assert_eq!((r40.dc, r40.success, fat, c.strain), (12, false, 1, 2));

        let r61 = c.resolve_fatigue(13, 0, 1, PowerId::FireShaping, 61, &mut fat);
        assert_eq!((r61.dc, r61.success, fat, c.strain), (13, true, 1, 3));

        let r121 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 121, &mut fat);
        assert_eq!((r121.dc, r121.success, fat, c.strain), (11, true, 1, 1));

        assert!(c.talent_reset());
        assert_eq!((c.strain, fat), (0, 1));
    }
}
