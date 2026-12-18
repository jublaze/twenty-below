use super::*;
use crate::paths::{Feature, Role, SkillId};
use crate::powers::PowerId;
use crate::rules::{hits, Attitude, Foe, RollRecord, TraitKind};

// Authentic True20 Combat Resolver:
// - 1..=3 active foes (primary `foe` + `foes` queue/companions)
// - Attack/Defense/Damage tradeoffs (Power Attack, Defensive Attack, All-Out Attack, Accurate Attack)
// - Maneuvers: Feint (Bluff), Demoralize (Intimidate), Assess (Sense Motive), Trip, Guard/Defend (+4/+6)
// - Critical Threat + Confirmation Roll (+3 Toughness DC on confirm)
// - Sneak Attack vs flat-footed/feinted/stunned foes
// - Cleave follow-up on downing a foe when another stands
// - Defender Armored Counterattack, Counterattack Opportunity, Indomitable, Draining Defense
// - Unified True20 Supernatural Power casting & Revised Fatigue
// - In-combat Parley (Diplomacy / Bluff / Intimidate / Bribe) for intelligent foes
// - Real Bestiary special traits targeting Fortitude / Reflex / Will saves!

impl Game {
    pub fn record_seen(&mut self, kind: usize) {
        if !self.hero.seen_species.contains(&kind) {
            self.hero.seen_species.push(kind);
        }
    }

    pub fn record_assessed(&mut self, kind: usize) {
        self.record_seen(kind);
        if !self.hero.assessed_species.contains(&kind) {
            self.hero.assessed_species.push(kind);
        }
    }

    /// True20 roll helper honoring Core Improved Roll (Conviction floor 11: if die < 11, add 10).
    pub fn roll_check(&mut self) -> i32 {
        let mut d = self.roll();
        if self.hero.improved_next {
            self.hero.improved_next = false;
            if d < 11 {
                d += 10;
            }
        }
        d
    }

    /// Unified True20 Supernatural Power fatigue check.
    pub fn cast_fatigue_check(&mut self, power: PowerId) -> Option<RollRecord> {
        if !power.fatiguing() {
            return None;
        }
        let die = self.roll();
        let will = self.will() - self.health.penalty();
        let level = self.level;
        let now = self.minutes;
        let mut fat = self.fatigue;
        let rec = self
            .hero
            .casting
            .resolve_fatigue(die, will, level, power, now, &mut fat);
        self.fatigue = fat;
        self.push_roll(rec.clone());
        Some(rec)
    }

    /// Unified True20 Supernatural Power activation outside combat (field/town/hearth).
    pub fn activate_field_power(&mut self, power: PowerId) -> String {
        if !self.knows_power(power) {
            return format!("Thou hast not learned {}.", power.name());
        }
        if power.fatiguing() && !self.power_cost() {
            return text("Too exhausted to channel supernatural power.");
        }
        let fat_msg = self
            .cast_fatigue_check(power)
            .map(|r| format!(" {}", r.summary()))
            .unwrap_or_default();
        match power {
            PowerId::LightShaping => {
                for y in -3..=3 {
                    for x in -3..=3 {
                        let q = [self.pos[0] + x, self.pos[1] + y];
                        if at(self.map(), q) != '#' && !self.floors[self.depth].seen.contains(&q) {
                            self.floors[self.depth].seen.push(q);
                        }
                    }
                }
                self.journey.lost = false;
                self.journey.omen = true;
                format!("Light Shaping floods the passages and marks nearby threats.{fat_msg}")
            }
            PowerId::SecondSight => {
                let mut found = 0;
                for y in -4..=4 {
                    for x in -4..=4 {
                        let q = [self.pos[0] + x, self.pos[1] + y];
                        let c = at(self.map(), q);
                        if matches!(c, 'X' | 'O' | 'V' | 'B' | 'K') {
                            if !self.floors[self.depth].seen.contains(&q) {
                                self.floors[self.depth].seen.push(q);
                            }
                            if c == 'X' && !self.floors[self.depth].trap.contains(&q) {
                                self.floors[self.depth].trap.push(q);
                                found += 1;
                            }
                        }
                    }
                }
                self.journey.omen = true;
                format!("Second Sight pierces the stone ({found} traps exposed, landmarks glimpsed).")
            }
            PowerId::Cure => {
                let die = self.roll_check();
                let bonus = self.power_bonus(PowerId::Cure);
                let dc = 10 + self.health.wounds * 2 + i32::from(self.health.disabled) * 4;
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    "Cure",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Healed" } else { "No effect" },
                    format!("Power bonus {bonus:+}"),
                ));
                if ok {
                    self.health.recover();
                    if die + bonus >= dc + 5 {
                        self.health.recover();
                    }
                    format!("Warm light knits thy wounds ({}).{fat_msg}", self.health.label())
                } else {
                    format!("The Cure falters against the cold.{fat_msg}")
                }
            }
            PowerId::Ward => {
                self.hero.casting.ward_until = self.minutes + 60;
                self.journey.guard = true;
                format!("A shimmering Ward surrounds thee (+3 Defense for 1 hour).{fat_msg}")
            }
            PowerId::EnhanceAbility => {
                self.hero.casting.enhance_until = self.minutes + 60;
                format!("Enhance Ability sharpens thy focus (+2 key ability for 1 hour).{fat_msg}")
            }
            PowerId::ElementalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                format!("Flames dance along thy weapon (+2 fire damage for 1 hour).{fat_msg}")
            }
            PowerId::MindTouch => {
                self.hero.casting.mind_until = self.minutes + 60;
                format!("Mind Touch opens thy perception (+4 Diplomacy & Sense Motive for 1 hour).{fat_msg}")
            }
            PowerId::TruthReading => {
                self.hero.casting.mind_until = self.minutes + 60;
                format!("Truth-Reading attunes thine ear to every falsehood.{fat_msg}")
            }
            _ => format!("{} can only be directed at a target.", power.name()),
        }
    }

    /// True20 Conviction spends (Core + Trungeon Role Abilities).
    pub fn spend_conviction(&mut self, cmd: &str) -> String {
        if cmd == "rewind" {
            return self.perform_rewind();
        }
        if self.conviction <= 0 {
            return text("No Conviction remaining. Honor thy Nature or rest until midnight.");
        }
        match cmd {
            "determination" => {
                if self.role() != Role::Warrior {
                    return text("Determination is the Warrior's core ability.");
                }
                if !self.health.determination() {
                    return text("No Bruised or Hurt conditions to clear.");
                }
                self.conviction -= 1;
                format!(
                    "Determination! All Bruised & Hurt conditions cleared ({}).",
                    self.health.label()
                )
            }
            "talent" => {
                if self.role() != Role::Adept {
                    return text("The Talent is the Adept's core ability.");
                }
                if !self.hero.casting.talent_reset() {
                    return text("Casting strain is already at 0.");
                }
                self.conviction -= 1;
                text("The Talent! Accumulated casting strain cleared to +0 (existing fatigue remains).")
            }
            s if s.starts_with("expertise ") => {
                if self.role() != Role::Expert {
                    return text("Expertise is the Expert's core ability.");
                }
                let name = &s[10..];
                let Some(skill) = SkillId::from_str(name) else {
                    return text("Unknown skill for Expertise.");
                };
                self.conviction -= 1;
                self.hero.expertise_skill = Some(skill);
                self.hero.expertise_until = self.minutes + 60;
                format!(
                    "Expertise! +4 temporary ranks in {} for 60 minutes (total {:+}).",
                    skill.name(),
                    self.skill_total(skill)
                )
            }
            "improved" => {
                if self.hero.improved_next {
                    return text("Improved Roll is already primed for thy next d20.");
                }
                self.conviction -= 1;
                self.hero.improved_next = true;
                text("Conviction primed: thy next d20 roll has a floor of 11 (True20 Improved Roll).")
            }
            "recover" => {
                if self.health.is_sound() && self.fatigue == 0 {
                    return text("Already hale and rested.");
                }
                self.conviction -= 1;
                if self.fatigue > 0 {
                    self.fatigue = (self.fatigue - 1).max(0);
                } else {
                    self.health.recover();
                }
                format!(
                    "Instant Recovery! Condition: {} • Fatigue {}/4.",
                    self.health.label(),
                    self.fatigue
                )
            }
            "surge" => {
                if self.hero.extra_effort {
                    return text("Extra Effort is already active.");
                }
                self.conviction -= 1;
                self.hero.extra_effort = true;
                text("Extra Effort! Thy next strike or power gains +4 bonus.")
            }
            "draining" => {
                if !self.has_feature(Feature::DrainingDefense) {
                    return text("Requires the Draining Defense feat.");
                }
                self.conviction -= 1;
                self.hero.draining_defense = true;
                text("Draining Defense active! Foes who strike thee suffer fatigue.")
            }
            _ => text("Unknown Conviction use."),
        }
    }

    pub fn fight(&mut self, cmd: &str) -> String {
        // Allow Conviction abilities without consuming the foe's free turn (Core reaction timing!)
        if let Some(sub) = cmd.strip_prefix("conviction ") {
            return self.spend_conviction(sub);
        }
        // Legacy "rally" alias -> maps cleanly to role core ability or Instant Recovery so existing scripts & reflexes stay smooth!
        if cmd == "rally" {
            if self.conviction <= 0 {
                return text("No Conviction remaining. Honor thy Nature or rest.");
            }
            self.conviction -= 1;
            let note = match self.role() {
                Role::Warrior => {
                    if self.health.determination() {
                        "Determination clears all Bruised & Hurt"
                    } else {
                        self.health.recover();
                        "Warrior's grit recovers an injury"
                    }
                }
                Role::Adept => {
                    if self.hero.casting.talent_reset() {
                        "The Talent clears casting strain"
                    } else {
                        self.health.recover();
                        "Arcane focus restores poise"
                    }
                }
                Role::Expert => {
                    self.health.recover();
                    self.fatigue = (self.fatigue - 1).max(0);
                    "Second wind restores poise"
                }
            };
            self.advance();
            if self.health.dying {
                return self.rescue();
            }
            return self.enemy_turn(format!("{note} (+4 Defend)."), 4, false);
        }

        if cmd == "retreat" {
            let mut f = self.foe.take().unwrap();
            let die = self.roll_check();
            let esc = self.skill_total(SkillId::EscapeArtist).max(self.scores()[1] + self.combat_base() / 2);
            let foe_dc = 10 + f.spec().agility_size.max(0) + f.level / 3;
            let escaped = die + esc >= foe_dc || self.depth == 0 || f.rounds >= 1;
            self.push_roll(RollRecord::new(
                "Retreat",
                die,
                esc,
                foe_dc,
                escaped,
                if escaped { "Broke free" } else { "Pinned" },
                format!("Escape/DEX {esc:+}"),
            ));
            if escaped {
                if f.keeper {
                    self.floors[self.depth].foe = Some(f);
                }
                self.foes.clear();
                self.hero.danger = 0;
                self.pos = self.prev;
                self.advance();
                return text("Thou breakest away. Warden wounds will last.");
            } else {
                f.rounds += 1;
                self.foe = Some(f);
                self.advance();
                return self.enemy_turn(text("Blocked! Unable to disengage."), 0, false);
            }
        }

        // In-combat Parley for intelligent foes!
        if let Some(approach) = cmd.strip_prefix("parley ") {
            return self.combat_parley(approach);
        }

        // Combat maneuvers (Feint, Demoralize, Assess, Trip)
        if let Some(maneuver) = cmd.strip_prefix("maneuver ") {
            return self.combat_maneuver(maneuver);
        }

        // Explicit supernatural power cast (`cast fire_shaping`, `cast elemental_blast`, `cast cure`, etc.)
        if let Some(pname) = cmd.strip_prefix("cast ") {
            let Some(power) = PowerId::from_str(pname) else {
                return text("Unknown supernatural power.");
            };
            return self.combat_cast(power);
        }

        // Standard combat actions + tradeoffs
        if !matches!(
            cmd,
            "attack" | "power" | "guard" | "power_attack" | "defensive" | "all_out" | "accurate"
        ) {
            return text("Choose a combat action.");
        }

        // Legacy "power" button -> smartly dispatches by Path!
        // Wizard -> ElementalBlast/FireShaping; Cleric -> Cure if injured else DrainVitality/Fire;
        // Warrior -> Power Attack / Drive (NO casting fatigue!); Expert -> Feint/Sneak Strike!
        if cmd == "power" {
            match self.hero.path {
                PathId::Wizard => {
                    return self.combat_cast(if self.knows_power(PowerId::ElementalBlast) {
                        PowerId::ElementalBlast
                    } else {
                        PowerId::FireShaping
                    });
                }
                PathId::Cleric => {
                    if !self.health.is_sound() && self.knows_power(PowerId::Cure) {
                        return self.combat_cast(PowerId::Cure);
                    } else if self.knows_power(PowerId::DrainVitality) {
                        return self.combat_cast(PowerId::DrainVitality);
                    } else if self.knows_power(PowerId::Ward) && !self.hero.casting.ward_active(self.minutes) {
                        return self.combat_cast(PowerId::Ward);
                    } else {
                        return self.combat_cast(PowerId::Cure);
                    }
                }
                PathId::Fighter | PathId::Defender => {
                    // Warrior Power Attack — pure True20 martial tradeoff, ZERO casting fatigue!
                    return self.combat_strike("power_attack");
                }
                PathId::Thief | PathId::Assassin => {
                    // Expert Feint + Precision strike (if FastFeint or already flat-footed -> strike, else Feint!)
                    let already_open = self.foe.as_ref().is_some_and(|f| f.flat_footed || f.track.stunned);
                    if already_open || self.has_feature(Feature::FastFeint) {
                        if !already_open {
                            let _ = self.do_feint_roll();
                        }
                        return self.combat_strike("accurate");
                    } else {
                        return self.combat_maneuver("feint");
                    }
                }
            }
        }

        self.combat_strike(cmd)
    }

    fn combat_parley(&mut self, approach: &str) -> String {
        let mut f = self.foe.take().unwrap();
        if !f.is_intelligent() {
            self.foe = Some(f);
            return text("This creature has no mind for parley!");
        }
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let dc = f.attitude.improve_dc() + f.level / 2;
        let (skill, bonus_extra, label) = match approach {
            "diplomacy" => (SkillId::Diplomacy, self.reputation() / 2, "Parley (Diplomacy)"),
            "bluff" => (SkillId::Bluff, 0, "Parley (Bluff)"),
            "intimidate" => (SkillId::Intimidate, self.reputation() / 2, "Parley (Intimidate)"),
            "bribe" => {
                let min_bribe = 6 + f.level;
                let cost = (6 + f.level * 2).min(self.silver);
                if cost < min_bribe {
                    self.foe = Some(f);
                    return format!("Need at least {min_bribe} silver in purse to offer a bribe.");
                }
                self.silver -= cost;
                (SkillId::Diplomacy, 6, "Parley (Bribe)")
            }
            _ => {
                self.foe = Some(f);
                return text("Choose diplomacy, bluff, intimidate, or bribe.");
            }
        };
        let die = self.roll_check();
        let mod_total = self.skill_total(skill) + bonus_extra;
        let total = die + mod_total;
        let ok = total >= dc;
        let shift = if total >= dc + 5 { 2 } else if ok { 1 } else { 0 };
        f.attitude = f.attitude.shift(shift);
        self.push_roll(RollRecord::new(
            label,
            die,
            mod_total,
            dc,
            ok,
            if ok {
                format!("Attitude -> {}", f.attitude.name())
            } else {
                "Unmoved".into()
            },
            format!("{} {:+} + Mod {:+}", skill.name(), self.skill_total(skill), bonus_extra),
        ));
        if f.attitude >= Attitude::Friendly || (approach == "intimidate" && total >= dc + 5) {
            let name = f.name.clone();
            if f.keeper {
                self.floors[self.depth].cleared = true;
                self.floors[self.depth].foe = None;
            } else {
                self.hero.hunts += 1;
            }
            self.foes.clear();
            self.hero.reputation += 1;
            let verb = if approach == "intimidate" {
                format!("{name} breaks and yields the passage! (+1 Reputation)")
            } else {
                format!("{name} lowers its weapon ({}). The passage is yours without bloodshed! (+1 Reputation)", f.attitude.name())
            };
            return verb;
        }
        if ok {
            f.shaken = approach == "intimidate";
            f.flat_footed = approach == "bluff";
            self.foe = Some(f);
            return format!(
                "{} hesitates (Attitude now {}). Press the parley or strike!",
                self.foe.as_ref().unwrap().name,
                self.foe.as_ref().unwrap().attitude.name()
            );
        }
        self.foe = Some(f);
        self.enemy_turn(text("Your words fall flat."), 0, false)
    }

    fn do_feint_roll(&mut self) -> (bool, String) {
        let (lvl, will) = {
            let f = self.foe.as_ref().unwrap();
            (f.level, f.will)
        };
        let die = self.roll_check();
        let bluff = self.skill_total(SkillId::Bluff);
        let dc = 10 + lvl / 2 + will.max(0);
        let ok = die + bluff >= dc;
        if ok {
            self.foe.as_mut().unwrap().flat_footed = true;
        }
        let rec = RollRecord::new(
            "Feint (Bluff)",
            die,
            bluff,
            dc,
            ok,
            if ok { "Foe Flat-Footed" } else { "Saw through it" },
            format!("Bluff {bluff:+}"),
        );
        let msg = rec.summary();
        self.push_roll(rec);
        (ok, msg)
    }

    fn combat_maneuver(&mut self, maneuver: &str) -> String {
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let summary = match maneuver {
            "feint" => {
                let (ok, _) = self.do_feint_roll();
                if ok {
                    text("Feint succeeds! Foe is flat-footed for your next strike.")
                } else {
                    text("Your feint is read.")
                }
            }
            "demoralize" => {
                let (lvl, will) = {
                    let f = self.foe.as_ref().unwrap();
                    (f.level, f.will)
                };
                let die = self.roll_check();
                let skill = if self.has_feature(Feature::Taunt) {
                    SkillId::Bluff
                } else {
                    SkillId::Intimidate
                };
                let bonus = self.skill_total(skill);
                let dc = 10 + lvl / 2 + will.max(0);
                let ok = die + bonus >= dc;
                if ok {
                    self.foe.as_mut().unwrap().shaken = true;
                }
                self.push_roll(RollRecord::new(
                    "Demoralize",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Shaken (-2)" } else { "Resisted" },
                    format!("{} {bonus:+}", skill.name()),
                ));
                if ok {
                    text("The foe is shaken (-2 Attack & Defense)!")
                } else {
                    text("The foe refuses to flinch.")
                }
            }
            "assess" => {
                let kind = self.foe.as_ref().unwrap().kind;
                let dc = 10 + self.foe.as_ref().unwrap().level / 2;
                let die = self.roll_check();
                let sm = self.skill_total(SkillId::SenseMotive);
                let ok = die + sm >= dc;
                if ok {
                    self.record_assessed(kind);
                    self.journey.omen = true;
                    if let Some(f) = &mut self.foe {
                        f.assessed = true;
                    }
                }
                self.push_roll(RollRecord::new(
                    "Assessment",
                    die,
                    sm,
                    dc,
                    ok,
                    if ok { "Codex revealed +2 Insight" } else { "Inconclusive" },
                    format!("Sense Motive {sm:+}"),
                ));
                if ok {
                    let f = self.foe.as_ref().unwrap();
                    format!(
                        "Assessed! Saves Fort {:+} Ref {:+} Will {:+} • Trait: {}.",
                        f.fort,
                        f.reflex,
                        f.will,
                        f.trait_kind().name()
                    )
                } else {
                    text("You cannot read its guard yet.")
                }
            }
            "trip" => {
                let dc = {
                    let f = self.foe.as_ref().unwrap();
                    10 + f.attack.max(f.fort)
                };
                let die = self.roll_check();
                let bonus = self.combat_base() + self.scores()[0].max(self.scores()[1]);
                let ok = die + bonus >= dc;
                if ok {
                    let f = self.foe.as_mut().unwrap();
                    f.track.stunned = true;
                    f.flat_footed = true;
                }
                self.push_roll(RollRecord::new(
                    "Trip",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Tripped & Prone" } else { "Kept footing" },
                    format!("Combat+Abil {bonus:+}"),
                ));
                if ok {
                    return text("Tripped! The foe crashes down and loses its counterattack.");
                } else {
                    text("The foe keeps its footing.")
                }
            }
            _ => return text("Unknown maneuver."),
        };
        self.enemy_turn(summary, 0, false)
    }

    fn combat_cast(&mut self, power: PowerId) -> String {
        if !self.knows_power(power) {
            return format!("Thou hast not learned {}.", power.name());
        }
        if power.fatiguing() && !self.power_cost() {
            return text("Too weary to cast. Strike, Defend, or spend Conviction.");
        }
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let _ = self.cast_fatigue_check(power);
        let surge = if std::mem::take(&mut self.hero.extra_effort) { 4 } else { 0 };
        let empower = self.feature_count(Feature::Empower) * 2;

        match power {
            PowerId::Cure => {
                let die = self.roll_check();
                let bonus = self.power_bonus(PowerId::Cure) + surge;
                let dc = 10 + self.health.wounds * 2;
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    "Cure",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Recovered" } else { "Failed" },
                    format!("Cure {bonus:+}"),
                ));
                let msg = if ok {
                    self.health.recover();
                    format!("Cure restores thy strength ({}).", self.health.label())
                } else {
                    text("The Cure sputters.")
                };
                self.enemy_turn(msg, 2, false)
            }
            PowerId::Ward => {
                self.hero.casting.ward_until = self.minutes + 60;
                self.enemy_turn(text("Ward flares (+3 Defense)!"), 3, false)
            }
            PowerId::EnhanceAbility => {
                self.hero.casting.enhance_until = self.minutes + 60;
                self.enemy_turn(text("Enhance Ability surges (+2 key ability)!"), 0, false)
            }
            PowerId::ElementalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                self.enemy_turn(text("Flames wreathe thy blade (+2 fire damage)!"), 0, true)
            }
            PowerId::LightShaping => {
                let mut f = self.foe.take().unwrap();
                let dc = self.power_save_dc() + surge;
                let ref_die = self.roll();
                let saved = ref_die + f.reflex >= dc;
                let mut extra = if !saved {
                    f.shaken = true;
                    f.flat_footed = true;
                    "Dazzled (-2 & flat-footed)!".to_owned()
                } else {
                    "Shields its eyes.".to_owned()
                };
                // Vampires take real burn from Light Shaping!
                if f.kind == 12 {
                    let tdie = self.roll();
                    let (tmsg, trec) = f.track.save_detailed(tdie, f.toughness, 5 + empower, true);
                    self.push_roll(trec);
                    extra = format!("Sunlight sears the Vampire! {tmsg}");
                    if f.is_down() {
                        return self.finish_foe(f, extra);
                    }
                }
                self.foe = Some(f);
                self.enemy_turn(format!("Light Shaping flares! {extra}"), 0, false)
            }
            PowerId::FireShaping | PowerId::ElementalBlast => {
                let mut f = self.foe.take().unwrap();
                let old_wounds = f.track.wounds;
                let is_blast = power == PowerId::ElementalBlast;
                let atk = self.combat_base()
                    + self.scores()[1]
                    + self.scores()[self.hero.path.power_ability_index()]
                    + (self.level + 1) / 4
                    + i32::from(is_blast && self.has_feature(Feature::SupernaturalFocusBlast)) * 3
                    + surge
                    - self.health.penalty()
                    - self.fatigue;
                let def = f.effective_defense(std::mem::take(&mut self.journey.omen));
                let roll = self.roll_check();
                let hit = hits(roll, atk, def);
                self.push_roll(RollRecord::new(
                    power.name(),
                    roll,
                    atk,
                    def,
                    hit,
                    if hit { "Hit" } else { "Miss" },
                    format!("Spell Atk {atk:+} vs Def {def}"),
                ));
                let mut summary = format!("You {roll}{atk:+} vs {def}");
                if hit {
                    let dmg = (if is_blast { 4 } else { 3 })
                        + self.scores()[self.hero.path.power_ability_index()]
                        + self.level / 3
                        + self.weapon / 2
                        + empower
                        + if roll == 20 { 3 } else { 0 };
                    let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, dmg, true);
                    self.push_roll(trec);
                    if power == PowerId::FireShaping {
                        f.burning = 2; // ongoing flame & halts Troll regrowth!
                    }
                    summary.push_str(&format!("  •  {} ({tmsg})", f.track.label()));
                    if f.is_down() {
                        return self.finish_foe(f, summary);
                    }
                    if f.track.wounds > old_wounds {
                        self.foe = Some(f);
                        return format!("{summary}   /   Stunned. No counterattack.");
                    }
                } else {
                    summary.push_str("  miss");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, true)
            }
            PowerId::ColdShaping | PowerId::DrainVitality => {
                let mut f = self.foe.take().unwrap();
                let dc = self.power_save_dc() + surge;
                let fdie = self.roll();
                let saved = fdie + f.fort >= dc;
                self.push_roll(RollRecord::new(
                    power.name(),
                    fdie,
                    f.fort,
                    dc,
                    !saved,
                    if !saved { "Afflicted" } else { "Resisted" },
                    format!("Foe Fort {:+} vs DC {dc}", f.fort),
                ));
                let summary = if !saved {
                    f.fatigued = (f.fatigued + 1).min(3);
                    if power == PowerId::DrainVitality {
                        self.health.recover();
                        let (_, trec) = f.track.save_detailed(self.roll(), f.toughness, 4 + empower, true);
                        self.push_roll(trec);
                        format!("Drain Vitality saps foe & mends thee ({})!", f.track.label())
                    } else {
                        f.track.stunned = true;
                        format!("Cold Shaping numbs {} (fatigued & stunned)!", f.name)
                    }
                } else {
                    format!("{} resists {}.", f.name, power.name())
                };
                if f.is_down() {
                    return self.finish_foe(f, summary);
                }
                if f.track.stunned {
                    f.track.stunned = false;
                    self.foe = Some(f);
                    return format!("{summary}   /   Stunned. No counterattack.");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, false)
            }
            PowerId::MoveObject => {
                let mut f = self.foe.take().unwrap();
                let die = self.roll_check();
                let bonus = self.power_bonus(PowerId::MoveObject) + surge;
                let dc = 10 + f.fort.max(f.reflex);
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    "Move Object",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Hurled back" } else { "Stood firm" },
                    format!("Power {bonus:+}"),
                ));
                if ok {
                    f.flat_footed = true;
                    f.track.stunned = true;
                    self.foe = Some(f);
                    return text("Telekinetic shove throws the foe off balance (No counterattack)!");
                }
                self.foe = Some(f);
                self.enemy_turn(text("The foe braces against the shove."), 0, false)
            }
            _ => self.enemy_turn(text("Power has no combat target."), 0, false),
        }
    }

    fn combat_strike(&mut self, cmd: &str) -> String {
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let mut f = self.foe.take().unwrap();
        let old_wounds = f.track.wounds;
        let surge = if std::mem::take(&mut self.hero.extra_effort) { 4 } else { 0 };
        let omen = std::mem::take(&mut self.journey.omen);

        // True20 Attack/Defense/Damage Tradeoffs!
        let (atk_mod, dmg_mod, block) = match cmd {
            "guard" => (
                -3,
                0,
                if self.has_feature(Feature::ImprovedDefense) || self.training[1] >= 3 {
                    6
                } else {
                    4
                },
            ),
            "power_attack" => {
                let shift = (2 + self.level / 5).min(5);
                (-shift, shift + 2, 0)
            }
            "defensive" => (-2, 0, 2),
            "all_out" => (2, 1, -2),
            "accurate" => (2, -1, 0),
            _ => (0, 0, 0),
        };

        let is_fire_weapon = self.hero.casting.weapon_active(self.minutes);
        let atk = self.attack() + atk_mod + surge + if omen { 2 } else { 0 };
        let foe_ff = f.flat_footed || f.track.stunned || omen;
        let defense = f.effective_defense(omen);
        let roll = self.roll_check();
        let hit = hits(roll, atk, defense);

        // True20 Critical Threat + Confirmation Roll!
        let mut crit_confirmed = false;
        if hit && roll >= self.crit_threat() {
            let confirm = self.roll();
            crit_confirmed = hits(confirm, atk, defense);
        }

        // Sneak Attack bonus if foe is flat-footed / feinted / stunned!
        let sneak_picks = self.feature_count(Feature::SneakAttack);
        let sneak_bonus = if hit && foe_ff && sneak_picks > 0 {
            1 + sneak_picks
        } else {
            0
        };

        self.push_roll(RollRecord::new(
            if cmd == "power_attack" {
                "Power Attack"
            } else if cmd == "guard" {
                "Defend & Strike"
            } else {
                "Attack"
            },
            roll,
            atk,
            defense,
            hit,
            if crit_confirmed {
                "CRITICAL HIT"
            } else if hit && sneak_bonus > 0 {
                "Sneak Attack!"
            } else if hit {
                "Hit"
            } else {
                "Miss"
            },
            format!("Atk {:+} Tradeoff {:+} vs Def {defense}", self.attack(), atk_mod),
        ));

        let mut summary = format!("You {roll}{atk:+} vs {defense}");
        if hit {
            let damage = (self.melee_damage() + dmg_mod + sneak_bonus + if crit_confirmed { 3 } else { 0 }).max(1);
            let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, damage, true);
            self.push_roll(trec);
            f.flat_footed = false;
            if sneak_bonus > 0 && self.has_feature(Feature::CripplingStrike) {
                f.fatigued = (f.fatigued + 1).min(3);
            }
            let tag = if crit_confirmed {
                "CRIT! "
            } else if sneak_bonus > 0 {
                "Sneak! "
            } else {
                ""
            };
            summary.push_str(&format!("  •  {tag}{} ({tmsg})", f.track.label()));
            if f.is_down() {
                return self.finish_foe(f, summary);
            }
            if f.track.wounds > old_wounds {
                f.track.clear_round_stuns();
                self.foe = Some(f);
                return format!("{summary}   /   Stunned. No counterattack.");
            }
        } else {
            summary.push_str("  miss");
        }
        self.foe = Some(f);
        self.enemy_turn(summary, block, is_fire_weapon)
    }

    fn finish_foe(&mut self, f: Foe, summary: String) -> String {
        self.hero.victories += 1;
        if !f.keeper {
            self.hero.hunts += 1;
        }
        let loot = if f.keeper {
            6 + f.level * 2
        } else {
            4 + f.level
        };
        self.silver += loot;
        let floor = &mut self.floors[self.depth];
        if f.keeper {
            floor.cleared = true;
            floor.foe = None;
        }
        self.log.push(summary);

        // Multi-foe queue (e.g., 2 Alley Cutpurses or Footpads!) + True20 Cleave!
        if let Some(mut next_foe) = self.foes.pop() {
            let cleave_note = if self.has_feature(Feature::Cleave) {
                let roll = self.roll();
                let atk = self.attack();
                let def = next_foe.effective_defense(false);
                if hits(roll, atk, def) {
                    let (_, trec) = next_foe.track.save_detailed(self.roll(), next_foe.toughness, self.melee_damage(), true);
                    self.push_roll(trec);
                    format!(" Cleave strikes {} ({})!", next_foe.name, next_foe.track.label())
                } else {
                    " Cleave misses.".into()
                }
            } else {
                String::new()
            };
            if next_foe.is_down() {
                let msg = format!("Cleave fells {}!", next_foe.name);
                return self.finish_foe(next_foe, msg);
            }
            let next_name = next_foe.name.clone();
            self.foe = Some(next_foe);
            return format!("{} falls (+{loot}s).{cleave_note} {} steps up!", f.name, next_name);
        }

        self.hero.draining_defense = false;
        format!(
            "{} falls. +{loot} silver. {}",
            f.name,
            if f.keeper {
                "Find the silver bell."
            } else if self.depth == 0 {
                "The alley grows quiet."
            } else {
                "Hunt credited. More may come."
            }
        )
    }

    fn enemy_turn(&mut self, mut summary: String, block: i32, used_fire: bool) -> String {
        let mut f = self.foe.take().unwrap();
        f.rounds += 1;
        f.track.clear_round_stuns();

        // Ongoing Fire Shaping burn
        if f.burning > 0 {
            f.burning -= 1;
            let (_, trec) = f.track.save_detailed(self.roll(), f.toughness, 2, true);
            self.push_roll(trec);
            if f.is_down() {
                let msg = format!("{summary}  •  Flames fell {}!", f.name);
                return self.finish_foe(f, msg);
            }
        }

        // Bestiary Special Traits (every 3rd round unless blocked or countered!)
        let special = f.rounds % 3 == 0 && block <= 0;
        let mut bonus_dmg = 0;
        if special {
            match f.trait_kind() {
                TraitKind::Cutpurse | TraitKind::UrbanMugger => {
                    let stolen = self.silver.min(2);
                    self.silver -= stolen;
                    self.log.push(format!("Cutpurse: {stolen} silver lifted."));
                }
                TraitKind::Gnaw => {
                    self.food = (self.food - 1).max(0);
                    self.log.push(text("Gnaw! A ration is lost."));
                }
                TraitKind::Dread => {
                    let die = self.roll();
                    let dc = 11 + f.level / 3;
                    if die + self.will() < dc {
                        self.fatigue = (self.fatigue + 1).min(4);
                        self.log.push(text("Dread chills thy marrow: +1 fatigue."));
                    }
                }
                TraitKind::Fascinate | TraitKind::VampireGaze => {
                    let die = self.roll();
                    let dc = 12 + f.level / 2;
                    let ok = die + self.will() >= dc;
                    self.push_roll(RollRecord::new(
                        f.trait_kind().name(),
                        die,
                        self.will(),
                        dc,
                        ok,
                        if ok { "Resisted" } else { "Dazed & Fatigued" },
                        format!("Will {:+}", self.will()),
                    ));
                    if !ok {
                        self.fatigue = (self.fatigue + 1).min(4);
                        self.health.dazed = true;
                    }
                }
                TraitKind::Paralysis | TraitKind::Poison => {
                    let die = self.roll();
                    let dc = 11 + f.level / 2;
                    let ok = die + self.fort() >= dc;
                    self.push_roll(RollRecord::new(
                        f.trait_kind().name(),
                        die,
                        self.fort(),
                        dc,
                        ok,
                        if ok { "Resisted" } else { "Afflicted (+1 fatigue)" },
                        format!("Fortitude {:+}", self.fort()),
                    ));
                    if !ok {
                        self.fatigue = (self.fatigue + 1).min(4);
                    }
                }
                TraitKind::RegenFireHalted if !used_fire && f.burning == 0 => {
                    f.track.recover();
                    self.log.push(text("The troll knits a wound (fire halts regrowth!)."));
                }
                TraitKind::FrostBreath => {
                    let die = self.roll();
                    let dc = 12 + f.level / 2;
                    let ok = die + self.reflex() >= dc;
                    self.push_roll(RollRecord::new(
                        "Frostfire Breath",
                        die,
                        self.reflex(),
                        dc,
                        ok,
                        if ok { "Evaded" } else { "Chilled (-15 heat)" },
                        format!("Reflex {:+}", self.reflex()),
                    ));
                    let chill = if ok && self.has_feature(Feature::Evasion) {
                        0
                    } else if ok || self.has_feature(Feature::ElementalResistance) {
                        7
                    } else {
                        15
                    };
                    self.heat = (self.heat - chill).max(0);
                }
                TraitKind::Crush => {
                    bonus_dmg = 3;
                }
                TraitKind::CrownedVeteran => {
                    // The Last Kobold's signature finale special: Ringing Toll!
                    let die = self.roll();
                    let dc = 16;
                    let ok = die + self.will() >= dc;
                    if !ok {
                        self.fatigue = (self.fatigue + 1).min(4);
                        self.heat = (self.heat - 10).max(0);
                    }
                    bonus_dmg = 3;
                    self.log.push(text("The Last Kobold tolls its crown-bell!"));
                }
                _ => {}
            }
        }

        // Defender's Indomitable: every attack against Defender forces a Will save!
        if self.has_feature(Feature::Indomitable) && !f.shaken {
            let wdie = self.roll();
            let dc = 10 + self.level / 2 + self.scores()[2];
            if wdie + f.will < dc {
                f.shaken = true;
                self.log.push(text("Indomitable! Foe's nerve breaks (-2 Atk/Def)."));
            }
        }

        let roll = self.roll();
        let atk = f.effective_attack();
        let defense = (self.defence()
            + block
            + if std::mem::take(&mut self.journey.guard) { 5 } else { 0 })
        .max(5);
        let hit = hits(roll, atk, defense);

        // Defender Draining Defense: foe loses stamina on every attack
        if self.hero.draining_defense {
            f.fatigued = (f.fatigued + 1).min(3);
        }

        if hit {
            let lethal = !f.nonlethal_only;
            let sav = self.roll();
            let bonus = self.tough();
            let mut crit = 0;
            if roll == 20 && hits(self.roll(), atk, defense) {
                crit = 3;
            }
            let (check, trec) = self.health.save_detailed(
                sav,
                bonus,
                f.damage + crit + bonus_dmg,
                lethal,
            );
            let took_no_harm = trec.success;
            self.push_roll(trec);
            self.log
                .push(format!("{} {roll}{atk:+} vs {defense}   {check}", f.name));
            summary.push_str(&format!("    /    Foe hits  •  {check}"));

            // Defender Armored Counterattack!
            if took_no_harm && self.has_feature(Feature::ArmoredCounterattack) {
                let croll = self.roll();
                if hits(croll, self.attack(), f.effective_defense(false)) {
                    let (_, ctrec) = f.track.save_detailed(self.roll(), f.toughness, self.melee_damage(), true);
                    self.push_roll(ctrec);
                    summary.push_str(&format!("  •  Counterattack ({})!", f.track.label()));
                    if f.is_down() {
                        return self.finish_foe(f, summary);
                    }
                }
            }
        } else {
            summary.push_str(&format!("    /    Foe {roll}{atk:+} vs {defense}  miss"));
            // Defender Counterattack Opportunity!
            if self.has_feature(Feature::CounterattackOpportunity) {
                let croll = self.roll();
                if hits(croll, self.attack(), f.effective_defense(false)) {
                    let (_, ctrec) = f.track.save_detailed(self.roll(), f.toughness, self.melee_damage(), true);
                    self.push_roll(ctrec);
                    summary.push_str(&format!("  •  Riposte ({})!", f.track.label()));
                    if f.is_down() {
                        return self.finish_foe(f, summary);
                    }
                }
            }
        }
        self.foe = Some(f);
        summary
    }
}
