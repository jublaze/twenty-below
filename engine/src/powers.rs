use crate::paths::{Feature, Role};
use crate::rules::RollRecord;
use serde::{Deserialize, Serialize};

/// Authentic True20 Supernatural Power catalogue (Core Chapter 4).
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
}

pub const ALL_POWERS: [PowerId; 13] = [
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
        }
    }

    /// True20 Revised Ch. 4: whether normal use incurs a fatigue save.
    pub fn fatiguing(self) -> bool {
        !matches!(self, PowerId::SecondSight)
    }

    /// Optional higher power-specific base fatigue DC (0 means use standard 10 + ceil(level/2)).
    pub fn base_fatigue_dc(self) -> i32 {
        match self {
            PowerId::ElementalWeapon => 14,
            PowerId::DrainVitality => 15,
            PowerId::Cure => 12,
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
        )
    }
}

/// True20 Revised Chapter 4 Casting Strain & Abstinence Tracker.
/// - Every fatiguing power use increments `strain` by 1 (even if the Will save succeeds).
/// - `strain` clears ONLY after 60 consecutive minutes without ANY fatiguing power use,
///   OR immediately via Adept's `The Talent` Conviction spend.
/// - Clearing `strain` leaves existing fatigue levels intact!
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

    /// Current True20 fatigue save DC for a given adept level & power.
    /// Base DC = max(power.base_fatigue_dc(), 10 + ceil(level/2)) + strain.
    pub fn fatigue_dc(&self, level: i32, power: PowerId, now_minutes: u64) -> i32 {
        let mut copy = self.clone();
        copy.check_abstinence(now_minutes);
        let std_base = 10 + (level + 1) / 2;
        std_base.max(power.base_fatigue_dc()) + copy.strain
    }

    /// Resolve a True20 fatigue save (Will save vs DC), advance strain & timestamp.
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
        // True20 Revised Ch. 4: strain increases by 1 on EVERY fatiguing cast, success or failure.
        self.strain += 1;
        self.last_fatiguing_minute = Some(now_minutes);
        let outcome = if saved {
            format!("Resisted (strain now +{})", self.strain)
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

    /// Adept Core Ability — The Talent: resets accumulated strain to 0 without touching fatigue.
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
}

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

        // Minute 0: Level 1 -> base DC = 10 + ceil(1/2) = 11, strain 0 -> DC 11
        let r0 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 0, &mut fat);
        assert_eq!((r0.dc, r0.success, fat, c.strain), (11, true, 0, 1));

        // Minute 40 (< 60 min): strain still +1 -> DC 12, cast pushes strain to +2 and resets timer to 40
        let r40 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 40, &mut fat);
        assert_eq!((r40.dc, r40.success, fat, c.strain), (12, false, 1, 2));

        // Minute 61 (only 21 min since minute 40!): strain MUST NOT drop off individually! Still +2 -> DC 13
        let r61 = c.resolve_fatigue(13, 0, 1, PowerId::FireShaping, 61, &mut fat);
        assert_eq!((r61.dc, r61.success, fat, c.strain), (13, true, 1, 3));

        // Minute 121 (60 min uninterrupted since minute 61!): strain resets to 0 -> DC 11, fatigue stays 1!
        let r121 = c.resolve_fatigue(11, 0, 1, PowerId::FireShaping, 121, &mut fat);
        assert_eq!((r121.dc, r121.success, fat, c.strain), (11, true, 1, 1));

        // The Talent clears strain immediately while leaving fatigue == 1 intact!
        assert!(c.talent_reset());
        assert_eq!((c.strain, fat), (0, 1));
    }
}
