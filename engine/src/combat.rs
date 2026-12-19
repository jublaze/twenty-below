use super::*;
use crate::paths::{Feature, PathId, Role, SkillId};
use crate::powers::PowerId;
use crate::rules::{hits, Attitude, Foe, RollRecord, TraitKind};

// Authentic True20 3.0 Combat Resolver:
// - Multi-foe packs (1..=3 active foes) with free `target <idx>` switching!
// - AoE Powers (Fire Shaping, Cold Shaping, Psychic Blast + Widen Power, Mass Suggestion) hitting ALL standing foes!
// - All 11 Role-Paths' signature actions: Rage (Frost-Reaver), Smite Opponent (Bell-Knight),
//   Ranged Pin & Wild Empathy (Frost-Strider), Psionic suite (Mind-Seer), Inspire & Fascinate (Bell-Skald),
//   Power Attack / Cleave / Great Cleave / Counterattack / Sneak Attack / Fast Feint!
// - Multi-phase Milestone Bosses (Floors 5, 10, 15, 20 — esp. Lv 20 The Last Kobold!)
// - True20 Consumables Belt (`use alchemists_fire`, `use antitoxin`, `use warming_draught`, `use smoke_bomb`)
// - Visible Initiative & Surprise Round flow!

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
        let adept_level = crate::powers::adept_level_for_path(self.hero.path, self.level).max(1);
        let now = self.minutes;
        let mut fat = self.fatigue;
        let rec = self
            .hero
            .casting
            .resolve_fatigue(die, will, adept_level, power, now, &mut fat);
        self.fatigue = fat;
        if self.fatigue >= 4 {
            self.health.unconscious = true;
        }
        self.push_roll(rec.clone());
        Some(rec)
    }

    /// Use an item from the True20 Alchemical & Adventuring Belt (combat or corridor!).
    pub fn use_consumable(&mut self, item: &str) -> String {
        let in_combat = self.foe.is_some();
        match item.trim().to_ascii_lowercase().as_str() {
            "alchemists_fire" | "fire" => {
                if self.hero.consumables.alchemists_fire <= 0 {
                    return text("Alas, no Alchemist's Fire left.");
                }
                if !in_combat {
                    return text("Save Alchemist's Fire for foes—trolls hate it.");
                }
                self.hero.consumables.alchemists_fire -= 1;
                self.advance();
                if self.health.dying {
                    return self.rescue();
                }
                let mut f = self.foe.take().unwrap();
                let roll = self.roll_check();
                let atk = self.combat_base() + self.scores()[1] + 2;
                let def = (f.effective_defense(false) - 2).max(5); // Ranged touch!
                let hit = hits(roll, atk, def);
                self.push_roll(RollRecord::new(
                    "Alchemist's Fire",
                    roll,
                    atk,
                    def,
                    hit,
                    if hit { "Ablaze!" } else { "Splash" },
                    format!("Touch Atk {atk:+} vs {def}"),
                ));
                let dmg = if hit { 4 + self.level / 4 } else { 2 };
                let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, dmg, true);
                self.push_roll(trec);
                f.burning = 2; // Halts Troll regrowth!
                let summary = format!("Alchemist's Fire bursts! {} ({tmsg})", f.track.label());
                if f.is_down() {
                    return self.finish_foe(f, summary);
                }
                self.check_boss_phase(&mut f);
                self.foe = Some(f);
                self.enemy_turn(summary, 0, true)
            }
            "antitoxin" => {
                if self.hero.consumables.antitoxin <= 0 {
                    return text("No Antitoxin left.");
                }
                self.hero.consumables.antitoxin -= 1;
                self.hero.antitoxin_until = self.minutes + 60;
                self.fatigue = (self.fatigue - 1).max(0);
                let msg = text("Antitoxin clears thy blood! (+3 Fortitude, 1 hour, -1 Fatigue)");
                if in_combat {
                    self.advance();
                    return self.enemy_turn(msg, 2, false);
                }
                msg
            }
            "warming_draught" | "draught" | "warm" => {
                if self.hero.consumables.warming_draught <= 0 {
                    return text("No Warming Draughts left.");
                }
                self.hero.consumables.warming_draught -= 1;
                self.heat = (self.heat + 50).min(100);
                self.journey.cold = 0;
                self.fatigue = (self.fatigue - 1).max(0);
                let msg = text("Warming Draught! Spicy, hot, and good. (+50 Heat, -1 Fatigue)");
                if in_combat {
                    self.advance();
                    return self.enemy_turn(msg, 2, false);
                }
                msg
            }
            "smoke_bomb" | "smoke" => {
                if self.hero.consumables.smoke_bomb <= 0 {
                    return text("No Smoke Bombs left.");
                }
                if !in_combat {
                    return text("Save Smoke Bombs for running away.");
                }
                self.hero.consumables.smoke_bomb -= 1;
                let f = self.foe.take().unwrap();
                if f.keeper {
                    self.floors[self.depth].foe = Some(f);
                }
                self.foes.clear();
                self.hero.danger = 0;
                self.pos = self.prev;
                self.advance();
                text("Smoke Bomb! Poof! Thou slippest away.")
            }
            _ => text("Unknown belt item."),
        }
    }

    /// Unified True20 Supernatural Power activation outside combat (field/town/hearth).
    pub fn activate_field_power(&mut self, power: PowerId) -> String {
        if !self.knows_power(power) {
            return format!("Thou hast not learned {}.", power.name());
        }
        if power.fatiguing() && !self.power_cost() {
            return text("Alas, thou art too tired to cast.");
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
                format!("Light Shaping lights the halls and spots foes!{fat_msg}")
            }
            PowerId::SecondSight | PowerId::NatureReading => {
                let mut found = 0;
                for y in -4..=4 {
                    for x in -4..=4 {
                        let q = [self.pos[0] + x, self.pos[1] + y];
                        let c = at(self.map(), q);
                        if matches!(c, 'X' | 'O' | 'V' | 'B' | 'K' | 'F' | 'U') {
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
                format!("{} sees through stone! ({found} traps, key spots found){fat_msg}", power.name())
            }
            PowerId::SenseMinds | PowerId::BeastLink => {
                let k_pos = find(self.map(), 'K');
                if self.depth > 0 && !self.floors[self.depth].seen.contains(&k_pos) {
                    self.floors[self.depth].seen.push(k_pos);
                }
                self.journey.omen = true;
                self.hero.danger = 0;
                format!("{} hears every heartbeat! (Warden marked, patrols dodged){fat_msg}", power.name())
            }
            PowerId::Scrying | PowerId::ObjectReading => {
                if self.depth > 0 {
                    for ch in ['S', 'K', 'B', 'F', 'U', 'O', 'L'] {
                        let p = find(self.map(), ch);
                        if at(self.map(), p) != '#' && !self.floors[self.depth].seen.contains(&p) {
                            self.floors[self.depth].seen.push(p);
                        }
                    }
                }
                self.journey.omen = true;
                format!("{} maps every key spot on this floor!{fat_msg}", power.name())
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
                    format!("Huzzah! Warm light mends thee ({}).{fat_msg}", self.health.label())
                } else {
                    format!("Alas, thy Cure fizzles in the cold.{fat_msg}")
                }
            }
            PowerId::Ward => {
                self.hero.casting.ward_until = self.minutes + 60;
                self.journey.guard = true;
                format!("A bright Ward shields thee! (+3 Defense, 1 hour){fat_msg}")
            }
            PowerId::PsychicShield => {
                self.hero.casting.psychic_shield_until = self.minutes + 60;
                self.journey.guard = true;
                format!("Psychic Shield guards thy mind! (+3 Defense, +3 Will, 1 hour){fat_msg}")
            }
            PowerId::EnhanceAbility => {
                self.hero.casting.enhance_until = self.minutes + 60;
                format!("Enhance Ability boosts thee! (+2 main ability, 1 hour){fat_msg}")
            }
            PowerId::ElementalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                format!("Fire dances on thy blade! (+2 fire dmg, 1 hour){fat_msg}")
            }
            PowerId::SupernaturalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                format!("Holy light blesses thy blade! (+2 Atk, +3 Dmg, 1 hour){fat_msg}")
            }
            PowerId::GhostTouch => {
                self.hero.casting.ghost_touch_until = self.minutes + 60;
                format!("Ghost Touch glows on thy blade! (+2 vs ghosts & undead, 1 hour){fat_msg}")
            }
            PowerId::PsychicWeapon => {
                self.hero.casting.psychic_weapon_until = self.minutes + 60;
                format!("A glowing Psychic Weapon forms! (+3 psychic dmg, 1 hour){fat_msg}")
            }
            PowerId::MindOverBody => {
                self.heat = 100;
                self.journey.cold = 0;
                self.fatigue = (self.fatigue - 1).max(0);
                format!("Mind Over Body melts the chill! (+100 Heat, -1 Fatigue){fat_msg}")
            }
            PowerId::MindTouch | PowerId::TruthReading | PowerId::MindReading | PowerId::MindProbe | PowerId::HeartReading => {
                self.hero.casting.mind_until = self.minutes + 60;
                if self.depth > 0 {
                    let w = Foe::new(self.depth as i32, true);
                    self.record_assessed(w.kind);
                }
                format!("{} sharpens thy mind! (+4 Diplomacy & Sense Motive, Warden saves seen){fat_msg}", power.name())
            }
            PowerId::HeartShaping => {
                self.hero.casting.mind_until = self.minutes + 60;
                if self.depth == 0 {
                    if let Some(res) = crate::social::ResidentId::from_tile(self.tile()) {
                        self.resident_mut(res).attitude = self.resident_mut(res).attitude.shift(1);
                        return format!("Heart Shaping warms {}'s heart! (+1 Attitude){fat_msg}", res.name());
                    }
                }
                format!("Heart Shaping brings calm warmth! (+4 social checks, 1 hour){fat_msg}")
            }
            _ => format!("{} needs a foe to aim at.", power.name()),
        }
    }

    /// True20 Conviction spends (Core + Trungeon Role Abilities).
    pub fn spend_conviction(&mut self, cmd: &str) -> String {
        if cmd == "rewind" {
            if self.hero.ironbell {
                return text("Ironbell Mode bars rewind! Stand fast!");
            }
            return self.perform_rewind();
        }
        if self.conviction <= 0 {
            return text("No Conviction left. Follow thy Nature or sleep till midnight.");
        }
        match cmd {
            "determination" => {
                if self.role() != Role::Warrior {
                    return text("Only a Warrior hath Determination.");
                }
                if !self.health.determination() {
                    return text("Thou art neither Bruised nor Hurt. Lucky thee.");
                }
                self.conviction -= 1;
                format!("Determination! Bruised & Hurt cleared! ({})", self.health.label())
            }
            "talent" => {
                if self.role() != Role::Adept {
                    return text("Only an Adept hath The Talent.");
                }
                if !self.hero.casting.talent_reset() {
                    return text("Thou art not strained. Verily, thou art fine.");
                }
                self.conviction -= 1;
                text("The Talent! Casting strain reset to +0. (Fatigue stays.)")
            }
            s if s.starts_with("expertise ") => {
                if self.role() != Role::Expert {
                    return text("Only an Expert hath Expertise.");
                }
                let name = &s[10..];
                let Some(skill) = SkillId::from_str(name) else {
                    return text("No such skill for Expertise.");
                };
                self.conviction -= 1;
                self.hero.expertise_skill = Some(skill);
                self.hero.expertise_until = self.minutes + 60;
                format!(
                    "Expertise! +4 {} ranks for 60 min (total {:+}).",
                    skill.name(),
                    self.skill_total(skill)
                )
            }
            "improved" => {
                if self.hero.improved_next {
                    return text("Improved Roll is already ready!");
                }
                self.conviction -= 1;
                self.hero.improved_next = true;
                text("Improved Roll ready! Thy next d20 rolls at least 11.")
            }
            "recover" => {
                if self.health.is_sound() && self.fatigue == 0 {
                    return text("Thou art already fit and rested.");
                }
                self.conviction -= 1;
                if self.fatigue > 0 {
                    self.fatigue = (self.fatigue - 1).max(0);
                } else {
                    self.health.recover();
                }
                format!("Instant Recovery! {} • Fatigue {}/4.", self.health.label(), self.fatigue)
            }
            "surge" => {
                if self.hero.extra_effort {
                    return text("Extra Effort is already up!");
                }
                self.conviction -= 1;
                self.hero.extra_effort = true;
                text("Extra Effort! +4 to thy next hit or spell!")
            }
            "draining" => {
                if !self.has_feature(Feature::DrainingDefense) {
                    return text("Needs the Draining Defense feat.");
                }
                self.conviction -= 1;
                self.hero.draining_defense = true;
                text("Draining Defense up! Foes who hit thee grow Fatigued.")
            }
            _ => text("No such Conviction use."),
        }
    }

    pub fn fight(&mut self, cmd: &str) -> String {
        // Free reactions & target switching (do NOT consume a combat turn!)
        if let Some(sub) = cmd.strip_prefix("conviction ") {
            return self.spend_conviction(sub);
        }
        if let Some(tidx_s) = cmd.strip_prefix("target ") {
            let idx = tidx_s.trim().parse::<usize>().unwrap_or(0);
            if idx == 0 || self.foes.is_empty() {
                if let Some(f) = &self.foe {
                    return format!("Targeting {} (front).", f.name);
                }
                return text("No other foe to pick.");
            }
            let swap_i = (idx - 1) % self.foes.len();
            if let Some(cur) = self.foe.take() {
                let next = std::mem::replace(&mut self.foes[swap_i], cur);
                let name = next.name.clone();
                self.foe = Some(next);
                return format!("Targeting {} now!", name);
            }
        }
        if cmd == "target_next" {
            if !self.foes.is_empty() {
                if let Some(cur) = self.foe.take() {
                    self.foes.push(cur);
                    let next = self.foes.remove(0);
                    let name = next.name.clone();
                    self.foe = Some(next);
                    return format!("Targeting {}!", name);
                }
            }
            return text("There is but one foe. Hit that one.");
        }

        // Belt consumables in combat!
        if let Some(item) = cmd.strip_prefix("use ") {
            return self.use_consumable(item);
        }

        // Class Signature Free/Standard Actions: Rage, Smite, Inspire!
        if cmd == "rage" {
            if !self.has_feature(Feature::Rage) {
                return text("Needs Frost-Reaver's Rage feat.");
            }
            if self.hero.raging_rounds > 0 {
                return text("Thou art already in a Rage!");
            }
            let dur = (4 + self.scores()[2].max(1) + self.feature_count(Feature::Rage)).max(4);
            self.hero.raging_rounds = dur;
            return format!(
                "RAGE! (+{} Atk/Dmg, +{} Toughness, +2 Will, -2 Def, {dur} rounds!)",
                2 + (self.feature_count(Feature::Rage) - 1) / 2,
                2 + (self.feature_count(Feature::Rage) - 1) / 2
            );
        }
        if cmd == "smite" {
            if !self.has_feature(Feature::SmiteOpponent) {
                return text("Needs Bell-Knight's Smite Opponent feat.");
            }
            if self.hero.smite_primed {
                return text("Smite Opponent is already ready!");
            }
            self.hero.smite_primed = true;
            return text("Smite Opponent primed! Next hit adds CHA to Atk & +Lv/2 Dmg!");
        }
        if cmd == "inspire" {
            if !self.has_feature(Feature::Inspire) {
                return text("Needs Bell-Skald's Inspire feat.");
            }
            let die = self.roll_check();
            let perf = self.skill_total(SkillId::Perform);
            let dc = 12;
            let ok = die + perf >= dc;
            let ranks = self.feature_count(Feature::Inspire).clamp(1, 6);
            let bonus = if ok { (1 + (ranks - 1) / 2).clamp(1, 4) } else { 1 };
            self.hero.inspire_bonus = bonus;
            self.push_roll(RollRecord::new(
                "Inspire (Perform)",
                die,
                perf,
                dc,
                ok,
                format!("+{bonus} Atk/Dmg/Saves"),
                format!("Perform {perf:+}"),
            ));
            return format!("Huzzah! Thy ballad rings out! (+{bonus} Atk, Dmg & Saves)");
        }

        // Legacy "rally" alias -> role core ability or Instant Recovery
        if cmd == "rally" {
            if self.conviction <= 0 {
                return text("No Conviction left. Follow thy Nature or rest.");
            }
            self.conviction -= 1;
            let note = match self.role() {
                Role::Warrior => {
                    if self.health.determination() {
                        "Determination clears Bruised & Hurt"
                    } else {
                        self.health.recover();
                        "Warrior grit mends a wound"
                    }
                }
                Role::Adept => {
                    if self.hero.casting.talent_reset() {
                        "The Talent clears casting strain"
                    } else {
                        self.health.recover();
                        "Thy magic steadies thee"
                    }
                }
                Role::Expert => {
                    self.health.recover();
                    self.fatigue = (self.fatigue - 1).max(0);
                    "Thou catchest thy breath"
                }
            };
            self.advance();
            if self.health.dying {
                return self.rescue();
            }
            return self.enemy_turn(format!("{note} (+4 Defense)."), 4, false);
        }

        if cmd == "retreat" {
            let mut f = self.foe.take().unwrap();
            let die = self.roll_check();
            let esc = self.skill_total(SkillId::EscapeArtist).max(self.scores()[1] + self.combat_base() / 2);
            let foe_dc = 10 + f.spec().agility_size.max(0) + f.level / 3;
            let escaped = die + esc >= foe_dc || self.depth == 0 || f.rounds >= 1 || f.keeper;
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
                return text("Thou breakest away. Warden wounds stay.");
            } else {
                f.rounds += 1;
                self.foe = Some(f);
                self.advance();
                return self.enemy_turn(text("Fie! Blocked—thou canst not flee!"), 0, false);
            }
        }

        if let Some(approach) = cmd.strip_prefix("parley ") {
            return self.combat_parley(approach);
        }

        if let Some(maneuver) = cmd.strip_prefix("maneuver ") {
            return self.combat_maneuver(maneuver);
        }

        if let Some(pname) = cmd.strip_prefix("cast ") {
            let Some(power) = PowerId::from_str(pname) else {
                return text("No such power.");
            };
            return self.combat_cast(power);
        }

        if !matches!(
            cmd,
            "attack" | "power" | "guard" | "power_attack" | "defensive" | "all_out" | "accurate"
        ) {
            return text("Pick a fight move.");
        }

        // Smart Path Signature "power" dispatch for ALL 11 paths!
        if cmd == "power" {
            match self.hero.path {
                PathId::Wizard => {
                    return self.combat_cast(if !self.foes.is_empty() && self.knows_power(PowerId::FireShaping) {
                        PowerId::FireShaping
                    } else if self.knows_power(PowerId::ElementalBlast) {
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
                PathId::Psion => {
                    if self.knows_power(PowerId::PsychicBlast) {
                        return self.combat_cast(PowerId::PsychicBlast);
                    } else if self.knows_power(PowerId::Bliss) {
                        return self.combat_cast(PowerId::Bliss);
                    } else if self.knows_power(PowerId::PsychicWeapon)
                        && !self.hero.casting.psychic_weapon_active(self.minutes)
                    {
                        return self.combat_cast(PowerId::PsychicWeapon);
                    } else if self.knows_power(PowerId::PsychicShield)
                        && !self.hero.casting.psychic_shield_active(self.minutes)
                    {
                        return self.combat_cast(PowerId::PsychicShield);
                    } else {
                        return self.combat_strike("accurate");
                    }
                }
                PathId::Barbarian => {
                    if self.hero.raging_rounds == 0 {
                        let dur = (4 + self.scores()[2].max(1) + self.feature_count(Feature::Rage)).max(4);
                        self.hero.raging_rounds = dur;
                    }
                    return self.combat_strike("power_attack");
                }
                PathId::BellKnight => {
                    if !self.health.is_sound() && self.knows_power(PowerId::Cure) && self.power_cost() {
                        return self.combat_cast(PowerId::Cure);
                    }
                    if self.has_feature(Feature::SmiteOpponent) {
                        self.hero.smite_primed = true;
                    }
                    return self.combat_strike("power_attack");
                }
                PathId::Ranger => {
                    if self.has_feature(Feature::RangedPin) {
                        return self.combat_maneuver("pin");
                    }
                    return self.combat_strike("accurate");
                }
                PathId::Bard => {
                    if self.hero.inspire_bonus == 0 {
                        let _ = self.fight("inspire");
                    }
                    if self.knows_power(PowerId::MassSuggestion) && !self.foes.is_empty() && self.power_cost() {
                        return self.combat_cast(PowerId::MassSuggestion);
                    }
                    if self.knows_power(PowerId::Suggestion) && self.power_cost() {
                        return self.combat_cast(PowerId::Suggestion);
                    }
                    return self.combat_strike("accurate");
                }
                PathId::Fighter | PathId::Defender => {
                    return self.combat_strike("power_attack");
                }
                PathId::Thief | PathId::Assassin => {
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
        let can_empathy = approach == "empathy" && f.is_beast() && self.has_feature(Feature::WildEmpathy);
        if !f.is_intelligent() && !can_empathy {
            self.foe = Some(f);
            return text(if self.has_feature(Feature::WildEmpathy) {
                "Use Wild Empathy to calm beasts!"
            } else {
                "This beast doth not chat."
            });
        }
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let dc = f.attitude.improve_dc() + f.level / 2;
        let (skill, bonus_extra, label) = match approach {
            "diplomacy" => (SkillId::Diplomacy, self.reputation() / 2, "Parley (Diplomacy)"),
            "empathy" => (SkillId::Survival, 2 + self.reputation() / 2, "Parley (Wild Empathy)"),
            "bluff" => (SkillId::Bluff, 0, "Parley (Bluff)"),
            "intimidate" => (SkillId::Intimidate, self.reputation() / 2, "Parley (Intimidate)"),
            "bribe" => {
                let min_bribe = 6 + f.level;
                let cost = (6 + f.level * 2).min(self.silver);
                if cost < min_bribe {
                    self.foe = Some(f);
                    return format!("Thou needest {min_bribe} silver to bribe this foe.");
                }
                self.silver -= cost;
                (SkillId::Diplomacy, 6, "Parley (Bribe)")
            }
            _ => {
                self.foe = Some(f);
                return text("Pick diplomacy, bluff, intimidate, bribe, or empathy.");
            }
        };
        let die = self.roll_check();
        let mod_total = self.skill_total(skill) + bonus_extra + if f.fascinated { 4 } else { 0 };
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
            if ok { format!("Attitude -> {}", f.attitude.name()) } else { "Unmoved".into() },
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
            return if approach == "intimidate" {
                format!("Huzzah! {name} backs off! The hall is thine. (+1 Reputation)")
            } else {
                format!("{name} drops its blade ({}). Thou passest without bloodshed! (+1 Reputation)", f.attitude.name())
            };
        }
        if ok {
            f.shaken = approach == "intimidate";
            f.flat_footed = approach == "bluff";
            self.foe = Some(f);
            return format!(
                "{} hesitates (Attitude: {}). Talk more or strike!",
                self.foe.as_ref().unwrap().name,
                self.foe.as_ref().unwrap().attitude.name()
            );
        }
        self.foe = Some(f);
        self.enemy_turn(text("Alas, thy words fall flat."), 0, false)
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
            if self.has_feature(Feature::SetUp) {
                self.hero.setup_bonus = 2;
            }
        }
        let rec = RollRecord::new(
            "Feint (Bluff)",
            die,
            bluff,
            dc,
            ok,
            if ok { "Foe Flat-footed" } else { "Saw through it" },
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
                    text("Feint works! Foe is Flat-footed for thy next hit.")
                } else {
                    text("Fie! The foe saw thy feint.")
                }
            }
            "demoralize" => {
                let (lvl, will) = {
                    let f = self.foe.as_ref().unwrap();
                    (f.level, f.will)
                };
                let die = self.roll_check();
                let skill = if self.has_feature(Feature::Taunt) || self.has_feature(Feature::Aggravate) {
                    SkillId::Bluff
                } else {
                    SkillId::Intimidate
                };
                let bonus = self.skill_total(skill);
                let dc = 10 + lvl / 2 + will.max(0);
                let ok = die + bonus >= dc;
                if ok {
                    self.foe.as_mut().unwrap().shaken = true;
                    if self.has_feature(Feature::SetUp) {
                        self.hero.setup_bonus = 2;
                    }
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
                    text("Foe is Shaken! (-2 Attack & Defense)")
                } else {
                    text("The foe doth not flinch.")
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
                    if ok { "Codex +2 Insight" } else { "Unclear" },
                    format!("Sense Motive {sm:+}"),
                ));
                if ok {
                    let f = self.foe.as_ref().unwrap();
                    format!(
                        "Sized up! Fort {:+} Ref {:+} Will {:+} • {}",
                        f.fort,
                        f.reflex,
                        f.will,
                        f.trait_kind().name()
                    )
                } else {
                    text("Thou canst not read its moves yet.")
                }
            }
            "trip" => {
                let dc = {
                    let f = self.foe.as_ref().unwrap();
                    10 + f.attack.max(f.fort)
                };
                let die = self.roll_check();
                let overrun = i32::from(self.has_feature(Feature::Overrun)) * 3;
                let bonus = self.combat_base() + self.scores()[0].max(self.scores()[1]) + overrun;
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
                    format!("Combat+Abil+Overrun {bonus:+}"),
                ));
                if ok {
                    return text("Tripped and Prone! Down it goes—no hit back.");
                } else {
                    text("The foe stays on its feet.")
                }
            }
            "pin" => {
                if !self.has_feature(Feature::RangedPin) {
                    return text("Needs Frost-Strider's Ranged Pin feat.");
                }
                let def = self.foe.as_ref().unwrap().effective_defense(false);
                let die = self.roll_check();
                let atk = self.attack();
                let ok = hits(die, atk, def);
                self.push_roll(RollRecord::new(
                    "Ranged Pin",
                    die,
                    atk,
                    def,
                    ok,
                    if ok { "Pinned & Flat-footed!" } else { "Missed" },
                    format!("Bow Atk {atk:+} vs {def}"),
                ));
                if ok {
                    let f = self.foe.as_mut().unwrap();
                    f.flat_footed = true;
                    f.track.stunned = true;
                    return text("Ranged Pin! Thy arrow pins its cloak—no hit back!");
                }
                text("Thy arrow bounces off stone.")
            }
            "fascinate" => {
                if !self.has_feature(Feature::Fascinate) {
                    return text("Needs Bell-Skald's Fascinate feat.");
                }
                let (lvl, will) = {
                    let f = self.foe.as_ref().unwrap();
                    (f.level, f.will)
                };
                let die = self.roll_check();
                let perf = self.skill_total(SkillId::Perform);
                let dc = 10 + lvl / 2 + will.max(0);
                let ok = die + perf >= dc;
                self.push_roll(RollRecord::new(
                    "Fascinate (Perform)",
                    die,
                    perf,
                    dc,
                    ok,
                    if ok { "Charmed! (-2 Def, +4 Parley)" } else { "Resisted" },
                    format!("Perform {perf:+}"),
                ));
                if ok {
                    let f = self.foe.as_mut().unwrap();
                    f.fascinated = true;
                    f.flat_footed = true;
                    return text("Thy song hooks the foe! (No hit back, +4 Parley)");
                }
                text("The foe shrugs off thy song.")
            }
            _ => return text("No such move."),
        };
        self.enemy_turn(summary, 0, false)
    }

    fn splash_aoe_flankers(&mut self, label: &str, dmg: i32, dc: i32, use_will: bool, burn: bool) -> String {
        if self.foes.is_empty() {
            return String::new();
        }
        let mut felled = 0usize;
        let mut hit_count = 0usize;
        let mut survivors = Vec::new();
        let flankers = std::mem::take(&mut self.foes);
        for mut fl in flankers {
            let sdie = self.roll();
            let save_mod = if use_will { fl.will } else { fl.reflex };
            let saved = sdie + save_mod >= dc;
            if !saved {
                hit_count += 1;
                if dmg > 0 {
                    let (_, trec) = fl.track.save_detailed(self.roll(), fl.toughness, dmg, true);
                    self.push_roll(trec);
                } else {
                    fl.shaken = true;
                    fl.flat_footed = true;
                    fl.fascinated = true;
                }
                if burn {
                    fl.burning = 2;
                }
            }
            if fl.is_down() {
                felled += 1;
                self.hero.victories += 1;
                self.hero.hunts += 1;
                self.silver += 4 + fl.level;
            } else {
                survivors.push(fl);
            }
        }
        self.foes = survivors;
        if felled > 0 {
            format!(" [{label}: {hit_count} side foes hit, {felled} felled!]")
        } else if hit_count > 0 {
            format!(" [{label}: {hit_count} side foes hit!]")
        } else {
            String::new()
        }
    }

    fn combat_cast(&mut self, power: PowerId) -> String {
        if !self.knows_power(power) {
            return format!("Thou hast not learned {}.", power.name());
        }
        if power.fatiguing() && !self.power_cost() {
            return text("Too tired to cast! Strike, guard, or spend Conviction.");
        }
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let _ = self.cast_fatigue_check(power);
        let surge = if std::mem::take(&mut self.hero.extra_effort) { 4 } else { 0 };
        let empower = self.feature_count(Feature::Empower) * 2;
        let dc = self.power_save_dc() + surge;

        match power {
            PowerId::Cure => {
                let die = self.roll_check();
                let bonus = self.power_bonus(PowerId::Cure) + surge;
                let heal_dc = 10 + self.health.wounds * 2;
                let ok = die + bonus >= heal_dc;
                self.push_roll(RollRecord::new(
                    "Cure",
                    die,
                    bonus,
                    heal_dc,
                    ok,
                    if ok { "Healed" } else { "Fizzled" },
                    format!("Cure {bonus:+}"),
                ));
                let msg = if ok {
                    self.health.recover();
                    format!("Cure mends thee! ({})", self.health.label())
                } else {
                    text("Alas, thy Cure fizzles.")
                };
                self.enemy_turn(msg, 2, false)
            }
            PowerId::Ward => {
                self.hero.casting.ward_until = self.minutes + 60;
                self.enemy_turn(text("Ward flares (+3 Defense)!"), 3, false)
            }
            PowerId::PsychicShield => {
                self.hero.casting.psychic_shield_until = self.minutes + 60;
                self.enemy_turn(text("Psychic Shield flares (+3 Defense & +3 Will)!"), 3, false)
            }
            PowerId::PsychicReflection => {
                self.hero.casting.psychic_reflect_until = self.minutes + 60;
                self.enemy_turn(text("Psychic Reflection bounces mind spells back!"), 2, false)
            }
            PowerId::PsychicTrap => {
                self.hero.casting.psychic_trap_active = true;
                self.enemy_turn(text("Psychic Trap set! Next foe to hit thee gets zapped."), 1, false)
            }
            PowerId::MindOverBody => {
                self.heat = 100;
                self.fatigue = (self.fatigue - 1).max(0);
                self.enemy_turn(text("Mind Over Body clears chill & 1 Fatigue!"), 2, false)
            }
            PowerId::EnhanceAbility => {
                self.hero.casting.enhance_until = self.minutes + 60;
                self.enemy_turn(text("Enhance Ability surges! (+2 main ability)"), 0, false)
            }
            PowerId::ElementalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                self.enemy_turn(text("Fire wraps thy blade! (+2 fire dmg)"), 0, true)
            }
            PowerId::SupernaturalWeapon => {
                self.hero.casting.weapon_until = self.minutes + 60;
                self.enemy_turn(text("Holy light blesses thy blade! (+2 Atk, +3 Dmg)"), 0, true)
            }
            PowerId::GhostTouch => {
                self.hero.casting.ghost_touch_until = self.minutes + 60;
                self.enemy_turn(text("Ghost Touch glows on thy blade! (+2 vs ghosts & undead)"), 0, false)
            }
            PowerId::PsychicWeapon => {
                self.hero.casting.psychic_weapon_until = self.minutes + 60;
                self.enemy_turn(text("A bright Psychic Weapon flares! (+3 psychic dmg)"), 0, false)
            }
            PowerId::MindReading => {
                let kind = self.foe.as_ref().unwrap().kind;
                self.record_assessed(kind);
                self.journey.omen = true;
                if let Some(f) = &mut self.foe {
                    f.assessed = true;
                    f.flat_footed = true;
                }
                self.enemy_turn(text("Mind Reading reads its plan! (Sized up & Flat-footed)"), 2, false)
            }
            PowerId::LightShaping => {
                let mut f = self.foe.take().unwrap();
                let ref_die = self.roll();
                let saved = ref_die + f.reflex >= dc;
                let mut extra = if !saved {
                    f.shaken = true;
                    f.flat_footed = true;
                    "Dazzled! (-2 & Flat-footed)".to_owned()
                } else {
                    "It shields its eyes.".to_owned()
                };
                if f.kind == 12 {
                    let tdie = self.roll();
                    let (tmsg, trec) = f.track.save_detailed(tdie, f.toughness, 5 + empower, true);
                    self.push_roll(trec);
                    extra = format!("Bright light burns the Vampire! {tmsg}");
                    if f.is_down() {
                        return self.finish_foe(f, extra);
                    }
                }
                self.check_boss_phase(&mut f);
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
                let mut summary = format!("Thou {roll}{atk:+} vs {def}");
                let dmg = (if is_blast { 4 } else { 3 })
                    + self.scores()[self.hero.path.power_ability_index()]
                    + self.level / 3
                    + self.weapon / 2
                    + empower
                    + if roll == 20 { 3 } else { 0 };
                if hit {
                    let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, dmg, true);
                    self.push_roll(trec);
                    if power == PowerId::FireShaping {
                        f.burning = 2;
                    }
                    summary.push_str(&format!("  •  {} ({tmsg})", f.track.label()));
                } else {
                    summary.push_str("  miss");
                }
                // Fire Shaping is an AoE flame cone — scorch flankers too!
                if power == PowerId::FireShaping {
                    summary.push_str(&self.splash_aoe_flankers("Fire Cone", (dmg - 1).max(2), dc, false, true));
                }
                if f.is_down() {
                    return self.finish_foe(f, summary);
                }
                let phase_msg = self.check_boss_phase(&mut f);
                if !phase_msg.is_empty() {
                    summary.push_str(&format!("  •  {phase_msg}"));
                }
                if hit && f.track.wounds > old_wounds {
                    self.foe = Some(f);
                    return format!("{summary}   /   Stunned! No hit back.");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, true)
            }
            PowerId::PsychicBlast | PowerId::Severance => {
                let mut f = self.foe.take().unwrap();
                let old_wounds = f.track.wounds;
                let widen = self.has_feature(Feature::WidenPowerBlast);
                let focus = i32::from(self.has_feature(Feature::SupernaturalFocusPsychicBlast)) * 3;
                let save_dc = dc + focus + if widen { 2 } else { 0 };
                let wdie = self.roll();
                let saved = wdie + f.will >= save_dc;
                let dmg = (if power == PowerId::Severance { 6 } else { 4 })
                    + self.scores()[self.hero.path.power_ability_index()]
                    + self.level / 3
                    + empower;
                self.push_roll(RollRecord::new(
                    power.name(),
                    wdie,
                    f.will,
                    save_dc,
                    !saved,
                    if !saved { "Mind rocked!" } else { "Half hit" },
                    format!("Foe Will {:+} vs DC {save_dc}", f.will),
                ));
                let applied = if saved { (dmg / 2).max(1) } else { dmg };
                let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, applied, true);
                self.push_roll(trec);
                let mut summary = format!("{} blasts {}! ({tmsg})", power.name(), f.name);
                if power == PowerId::PsychicBlast {
                    summary.push_str(&self.splash_aoe_flankers(
                        if widen { "Widened Psychic Blast" } else { "Psychic Blast" },
                        applied,
                        save_dc,
                        true,
                        false,
                    ));
                }
                if f.is_down() {
                    return self.finish_foe(f, summary);
                }
                let phase_msg = self.check_boss_phase(&mut f);
                if !phase_msg.is_empty() {
                    summary.push_str(&format!("  •  {phase_msg}"));
                }
                if !saved && (f.track.wounds > old_wounds || power == PowerId::Severance) {
                    self.foe = Some(f);
                    return format!("{summary}   /   Stunned! No hit back.");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, false)
            }
            PowerId::ColdShaping | PowerId::DrainVitality | PowerId::Pain => {
                let mut f = self.foe.take().unwrap();
                let fdie = self.roll();
                let saved = fdie + f.fort >= dc;
                self.push_roll(RollRecord::new(
                    power.name(),
                    fdie,
                    f.fort,
                    dc,
                    !saved,
                    if !saved { "Hit!" } else { "Resisted" },
                    format!("Foe Fort {:+} vs DC {dc}", f.fort),
                ));
                let mut summary = if !saved {
                    f.fatigued = (f.fatigued + 1).min(3);
                    if power == PowerId::DrainVitality {
                        self.health.recover();
                        let (_, trec) = f.track.save_detailed(self.roll(), f.toughness, 4 + empower, true);
                        self.push_roll(trec);
                        format!("Drain Vitality saps foe & mends thee ({})!", f.track.label())
                    } else if power == PowerId::Pain {
                        let (_, trec) = f.track.save_detailed(self.roll(), f.toughness, 5 + empower, true);
                        self.push_roll(trec);
                        f.shaken = true;
                        format!("Pain jolts {}! ({})", f.name, f.track.label())
                    } else {
                        f.track.stunned = true;
                        format!("Cold Shaping freezes {}! (Fatigued & Stunned)", f.name)
                    }
                } else {
                    format!("{} shrugs off {}.", f.name, power.name())
                };
                if power == PowerId::ColdShaping {
                    summary.push_str(&self.splash_aoe_flankers("Frost Wave", 2 + empower / 2, dc, false, false));
                }
                if f.is_down() {
                    return self.finish_foe(f, summary);
                }
                let phase_msg = self.check_boss_phase(&mut f);
                if !phase_msg.is_empty() {
                    summary.push_str(&format!("  •  {phase_msg}"));
                }
                if f.track.stunned {
                    f.track.stunned = false;
                    self.foe = Some(f);
                    return format!("{summary}   /   Stunned! No hit back.");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, false)
            }
            PowerId::Bliss | PowerId::Sleep | PowerId::Calm | PowerId::HeartShaping | PowerId::Suggestion | PowerId::MassSuggestion | PowerId::Dominate | PowerId::MindShaping | PowerId::BeastLink => {
                let mut f = self.foe.take().unwrap();
                let wdie = self.roll();
                let saved = wdie + f.will >= dc;
                self.push_roll(RollRecord::new(
                    power.name(),
                    wdie,
                    f.will,
                    dc,
                    !saved,
                    if !saved { "Mind Swayed!" } else { "Resisted" },
                    format!("Foe Will {:+} vs DC {dc}", f.will),
                ));
                let mut summary = if !saved {
                    match power {
                        PowerId::Sleep | PowerId::Dominate | PowerId::MindShaping if !f.is_milestone_boss() => {
                            f.track.unconscious = true;
                            let msg = format!("{} drops {} flat!", power.name(), f.name);
                            return self.finish_foe(f, msg);
                        }
                        PowerId::Calm | PowerId::HeartShaping | PowerId::BeastLink => {
                            f.attitude = f.attitude.shift(2);
                            f.fascinated = true;
                            format!("{} calms {}! (Attitude: {})", power.name(), f.name, f.attitude.name())
                        }
                        _ => {
                            f.track.stunned = true;
                            f.flat_footed = true;
                            f.shaken = true;
                            format!("{} rattles {}! (Stunned & Flat-footed)", power.name(), f.name)
                        }
                    }
                } else {
                    format!("{} shrugs off {}.", f.name, power.name())
                };
                if power == PowerId::MassSuggestion {
                    summary.push_str(&self.splash_aoe_flankers("Mass Suggestion", 0, dc, true, false));
                }
                if f.track.stunned || f.fascinated {
                    f.track.stunned = false;
                    self.foe = Some(f);
                    return format!("{summary}   /   No hit back!");
                }
                self.foe = Some(f);
                self.enemy_turn(summary, 0, false)
            }
            PowerId::MoveObject => {
                let mut f = self.foe.take().unwrap();
                let die = self.roll_check();
                let bonus = self.power_bonus(PowerId::MoveObject) + surge;
                let mdc = 10 + f.fort.max(f.reflex);
                let ok = die + bonus >= mdc;
                self.push_roll(RollRecord::new(
                    "Move Object",
                    die,
                    bonus,
                    mdc,
                    ok,
                    if ok { "Hurled back" } else { "Stood firm" },
                    format!("Power {bonus:+}"),
                ));
                if ok {
                    f.flat_footed = true;
                    f.track.stunned = true;
                    self.foe = Some(f);
                    return text("Thy mind-shove sends the foe flying! (No hit back)");
                }
                self.foe = Some(f);
                self.enemy_turn(text("The foe stands firm against thy shove."), 0, false)
            }
            _ => self.enemy_turn(text("That power doth not work in a fight."), 0, false),
        }
    }

    /// Multi-phase Milestone Warden transitions (Floors 5, 10, 15, and 20 The Last Kobold!)
    fn check_boss_phase(&mut self, f: &mut Foe) -> String {
        if !f.is_milestone_boss() || f.is_down() {
            return String::new();
        }
        let target_phase: u8 = if f.track.wounds >= 2 {
            3
        } else if f.track.wounds >= 1 || f.track.hurt >= 2 {
            2
        } else {
            1
        };
        if target_phase <= f.boss_phase {
            return String::new();
        }
        f.boss_phase = target_phase;
        match (f.level, target_phase) {
            (5, 2) => {
                f.attack += 1;
                f.damage += 1;
                "PHASE 2: Frost-Warden goes wild! (+1 Atk/Dmg)".into()
            }
            (5, 3) => {
                f.damage += 2;
                "PHASE 3: Warden roars! Ice cracks! (+2 Dmg)".into()
            }
            (10, 2) => {
                f.defense += 1;
                self.heat = (self.heat - 10).max(0);
                "PHASE 2: Cold bell-wave hits the room! (-10 Heat)".into()
            }
            (10, 3) => {
                f.attack += 2;
                "PHASE 3: Minotaur charges! (+2 Attack)".into()
            }
            (15, 2) => {
                self.heat = (self.heat - 14).max(0);
                "PHASE 2: Flash-freeze chills thy bones! (-14 Heat)".into()
            }
            (15, 3) => {
                f.damage += 2;
                "PHASE 3: Cinder-frost rage! (+2 Damage)".into()
            }
            (20, 2) => {
                if self.foes.is_empty() {
                    self.foes.push(Foe::spawn(0, 14, false));
                }
                "PHASE 2: Hark! The Last Kobold blows his horn! A Guard leaps in!".into()
            }
            (20, 3) => {
                f.attack += 2;
                f.damage += 2;
                "PHASE 3: TWENTIETH BELL! The Crowned Kobold fights madly! (+2 Atk/Dmg)".into()
            }
            _ => String::new(),
        }
    }

    fn combat_strike(&mut self, cmd: &str) -> String {
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        self.hero.duel_round += 1;
        let mut f = self.foe.take().unwrap();
        let old_wounds = f.track.wounds;
        let surge = if std::mem::take(&mut self.hero.extra_effort) { 4 } else { 0 };
        let setup = std::mem::take(&mut self.hero.setup_bonus);
        let omen = std::mem::take(&mut self.journey.omen);
        let smite = std::mem::take(&mut self.hero.smite_primed);
        let smite_atk = if smite { self.scores()[5].max(1) } else { 0 };
        let smite_dmg = if smite { (self.level / 2).max(2) } else { 0 };
        let charge_dmg = if self.hero.duel_round == 1 && self.has_feature(Feature::SpiritedCharge) { 3 } else { 0 };
        let undead_bonus = if f.is_undead() && (self.has_feature(Feature::GhostTouch) || self.hero.casting.ghost_touch_active(self.minutes)) { 2 } else { 0 };

        let imp_def = self.feature_count(Feature::ImprovedDefense);
        let (atk_mod, dmg_mod, block) = match cmd {
            "guard" => (
                -3,
                0,
                if imp_def >= 2 {
                    8
                } else if imp_def == 1 || self.training[1] >= 3 {
                    6
                } else {
                    4
                },
            ),
            "power_attack" => {
                // True20 Revised Ch. 3 Power Attack: 1-for-1 trade of Attack for Damage (up to 5 with feat)
                let shift = if self.has_feature(Feature::PowerAttack) {
                    (2 + self.level / 5).min(5)
                } else {
                    2
                };
                (-shift, shift, 0)
            }
            "defensive" => (-2, 0, 2),
            "all_out" => {
                // True20 Revised Ch. 3 All-out Attack: 1-for-1 trade of Defense for Attack
                let shift = if self.has_feature(Feature::AllOutAttack) { 3 } else { 2 };
                (shift, 0, -shift)
            }
            "accurate" => {
                // True20 Revised Ch. 3 Accurate Attack: 1-for-1 trade of Damage for Attack
                let shift = if self.has_feature(Feature::AccurateAttack) { 3 } else { 2 };
                (shift, -shift, 0)
            }
            _ => (0, 0, 0),
        };

        let is_fire_weapon = self.hero.casting.weapon_active(self.minutes);
        let atk = self.attack() + atk_mod + surge + setup + smite_atk + if omen { 2 } else { 0 };
        let foe_ff = f.flat_footed || f.track.stunned || omen;
        let imp_prec = i32::from(self.has_feature(Feature::ImprovedPreciseShot)) * 2;
        let defense = (f.effective_defense(omen) - imp_prec).max(5);
        let roll = self.roll_check();
        let hit = hits(roll, atk, defense);

        let mut crit_confirmed = false;
        if hit && roll >= self.crit_threat() {
            let confirm = self.roll();
            crit_confirmed = hits(confirm, atk, defense);
        }

        let sneak_picks = self.feature_count(Feature::SneakAttack);
        let sneak_bonus = if hit && foe_ff && sneak_picks > 0 { 1 + sneak_picks } else { 0 };

        let label = if smite {
            "Smite Opponent"
        } else if cmd == "power_attack" {
            "Power Attack"
        } else if cmd == "guard" {
            "Defend & Strike"
        } else {
            "Attack"
        };

        self.push_roll(RollRecord::new(
            label,
            roll,
            atk,
            defense,
            hit,
            if crit_confirmed {
                "CRITICAL HIT"
            } else if hit && smite {
                "SMITE HIT!"
            } else if hit && sneak_bonus > 0 {
                "Sneak Attack!"
            } else if hit {
                "Hit"
            } else {
                "Miss"
            },
            format!("Atk {:+} Tradeoff {:+} vs Def {defense}", self.attack(), atk_mod + smite_atk + setup),
        ));

        let mut summary = format!("Thou {roll}{atk:+} vs {defense}");
        if hit {
            let damage = (self.melee_damage()
                + dmg_mod
                + sneak_bonus
                + smite_dmg
                + charge_dmg
                + undead_bonus
                + if crit_confirmed { self.crit_damage_bonus() } else { 0 })
            .max(1);
            let (tmsg, trec) = f.track.save_detailed(self.roll(), f.toughness, damage, true);
            self.push_roll(trec);
            f.flat_footed = false;
            f.fascinated = false;
            if sneak_bonus > 0 && self.has_feature(Feature::CripplingStrike) {
                f.fatigued = (f.fatigued + 1).min(3);
            }
            let tag = if crit_confirmed {
                "CRIT! "
            } else if smite {
                "SMITE! "
            } else if sneak_bonus > 0 {
                "Sneak! "
            } else {
                ""
            };
            summary.push_str(&format!("  •  {tag}{} ({tmsg})", f.track.label()));
            if f.is_down() {
                return self.finish_foe(f, summary);
            }
            let phase_msg = self.check_boss_phase(&mut f);
            if !phase_msg.is_empty() {
                summary.push_str(&format!("  •  {phase_msg}"));
            }
            if f.track.wounds > old_wounds {
                f.track.clear_round_stuns();
                self.foe = Some(f);
                return format!("{summary}   /   Stunned! No hit back.");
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
        if self.depth == 0 && matches!(f.kind, 19 | 20) {
            self.hero.muggings_stopped += 1;
            self.hero.town_threat = (self.hero.town_threat - 1).max(0);
        }
        let loot = if f.keeper { 6 + f.level * 2 } else { 4 + f.level };
        self.silver += loot;
        let floor = &mut self.floors[self.depth];
        if f.keeper {
            floor.cleared = true;
            floor.foe = None;
        }
        self.log.push(summary);

        // Multi-foe queue + True20 Cleave / Great Cleave!
        if let Some(mut next_foe) = self.foes.pop() {
            let cleave_note = if self.has_feature(Feature::Cleave) || self.has_feature(Feature::GreatCleave) {
                let roll = self.roll();
                let atk = self.attack();
                let def = next_foe.effective_defense(false);
                if hits(roll, atk, def) {
                    let (_, trec) = next_foe.track.save_detailed(self.roll(), next_foe.toughness, self.melee_damage(), true);
                    self.push_roll(trec);
                    format!(" Cleave hits {}! ({})", next_foe.name, next_foe.track.label())
                } else {
                    " Cleave misses.".into()
                }
            } else {
                String::new()
            };
            if next_foe.is_down() {
                let msg = format!("{} fells {}!", if self.has_feature(Feature::GreatCleave) { "Great Cleave" } else { "Cleave" }, next_foe.name);
                return self.finish_foe(next_foe, msg);
            }
            let next_name = next_foe.name.clone();
            self.foe = Some(next_foe);
            return format!("{} falls (+{loot}s).{cleave_note} {} steps up!", f.name, next_name);
        }

        // End of combat cleanup (Rage end fatigue unless Tireless!)
        if self.hero.raging_rounds > 0 {
            self.hero.raging_rounds = 0;
            if !self.has_feature(Feature::Tireless) {
                self.fatigue = (self.fatigue + 1).min(4);
            }
        }
        self.hero.inspire_bonus = 0;
        self.hero.smite_primed = false;
        self.hero.draining_defense = false;
        format!(
            "{} falls. +{loot} silver. {}",
            f.name,
            if f.keeper {
                "Go get the silver bell!"
            } else if self.depth == 0 {
                "The alley grows quiet."
            } else {
                "Huzzah! Hunt counted."
            }
        )
    }

    fn enemy_turn(&mut self, mut summary: String, block: i32, used_fire: bool) -> String {
        let mut f = self.foe.take().unwrap();
        f.rounds += 1;
        f.track.clear_round_stuns();

        // Tick Rage duration
        if self.hero.raging_rounds > 0 {
            self.hero.raging_rounds -= 1;
            if self.hero.raging_rounds == 0 && !self.has_feature(Feature::Tireless) {
                self.fatigue = (self.fatigue + 1).min(4);
                self.log.push(text("Thy Rage fades (+1 Fatigue)."));
            }
        }

        if f.burning > 0 {
            f.burning -= 1;
            let (_, trec) = f.track.save_detailed(self.roll(), f.toughness, 2, true);
            self.push_roll(trec);
            if f.is_down() {
                let msg = format!("{summary}  •  Flames fell {}!", f.name);
                return self.finish_foe(f, msg);
            }
        }

        let special = f.rounds % 3 == 0 && block <= 0;
        let mut bonus_dmg = 0;
        if special {
            match f.trait_kind() {
                TraitKind::Cutpurse | TraitKind::UrbanMugger => {
                    let stolen = self.silver.min(2);
                    self.silver -= stolen;
                    self.log.push(format!("Cutpurse steals {stolen} silver! Fie!"));
                }
                TraitKind::Gnaw => {
                    self.food = (self.food - 1).max(0);
                    self.log.push(text("Chomp! It ate a ration."));
                }
                TraitKind::Dread | TraitKind::Fascinate | TraitKind::VampireGaze => {
                    let mut die = self.roll();
                    let dc = 12 + f.level / 2;
                    let mut ok = die + self.will() >= dc;
                    if !ok && self.has_feature(Feature::SecondChanceMental) {
                        die = self.roll();
                        ok = die + self.will() >= dc;
                    }
                    self.push_roll(RollRecord::new(
                        f.trait_kind().name(),
                        die,
                        self.will(),
                        dc,
                        ok,
                        if ok { "Resisted" } else { "Dazed & Fatigued" },
                        format!("Will {:+}", self.will()),
                    ));
                    if ok && self.hero.casting.psychic_reflect_active(self.minutes) {
                        f.shaken = true;
                        self.log.push(text("Psychic Reflection bounces it right back!"));
                    } else if !ok {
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
                        if ok { "Resisted" } else { "+1 Fatigue" },
                        format!("Fortitude {:+}", self.fort()),
                    ));
                    if !ok {
                        self.fatigue = (self.fatigue + 1).min(4);
                    }
                }
                TraitKind::RegenFireHalted if !used_fire && f.burning == 0 => {
                    f.track.recover();
                    self.log.push(text("The troll heals! (Fire stops that.)"));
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
                        if ok { "Dodged" } else { "Chilled (-15 Heat)" },
                        format!("Reflex {:+}", self.reflex()),
                    ));
                    let chill = if ok && self.has_feature(Feature::Evasion) {
                        0
                    } else if ok || self.has_feature(Feature::ElementalResistance) || self.has_feature(Feature::ImprovedEvasion) {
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
                    let die = self.roll();
                    let dc = 16;
                    let ok = die + self.will() >= dc;
                    if !ok {
                        self.fatigue = (self.fatigue + 1).min(4);
                        self.heat = (self.heat - 10).max(0);
                    }
                    bonus_dmg = 3;
                    self.log.push(text("Hark! The Last Kobold rings its crown-bell!"));
                }
                _ => {}
            }
        }

        if self.has_feature(Feature::Indomitable) && !f.shaken {
            let wdie = self.roll();
            let dc = 10 + self.level / 2 + self.scores()[2];
            if wdie + f.will < dc {
                f.shaken = true;
                self.log.push(text("Indomitable! The foe loses heart (-2 Atk/Def)."));
            }
        }

        // Psychic Trap backlash on foe attack!
        if std::mem::take(&mut self.hero.casting.psychic_trap_active) {
            let (_, ptrec) = f.track.save_detailed(self.roll(), f.toughness, 4 + self.level / 4, true);
            self.push_roll(ptrec);
            summary.push_str(&format!("  •  Psychic Trap snaps ({})!", f.track.label()));
            if f.is_down() {
                return self.finish_foe(f, summary);
            }
        }

        let roll = self.roll();
        let atk = f.effective_attack();
        let defense = (self.defence()
            + block
            + if std::mem::take(&mut self.journey.guard) { 5 } else { 0 })
        .max(5);
        let hit = hits(roll, atk, defense);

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
            let (check, trec) = self.health.save_detailed(sav, bonus, f.damage + crit + bonus_dmg, lethal);
            let took_no_harm = trec.success;
            self.push_roll(trec);
            self.log.push(format!("{} {roll}{atk:+} vs {defense}   {check}", f.name));
            summary.push_str(&format!("    /    Foe hits  •  {check}"));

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
