#![recursion_limit = "256"]

mod combat;
mod data;
mod descent;
mod heroes;
mod paths;
mod powers;
mod rules;
mod social;

use data::*;
use descent::*;
use heroes::Hero;
use paths::{Feature, PathId, Role, SkillId};
use powers::PowerId;
use rules::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use social::{town_scene_for_tile, ResidentId};
use std::{
    collections::VecDeque,
    fs,
    io::{self, BufRead, Write},
    path::PathBuf,
};

#[derive(Default, Clone, Serialize, Deserialize)]
struct Floor {
    seen: Vec<[i32; 2]>,
    cleared: bool,
    cache: bool,
    gate: bool,
    lit: bool,
    drank: bool,
    trap: Vec<[i32; 2]>,
    side: bool,
    riddle: bool,
    fought: bool,
    folded: bool,
    foe: Option<Foe>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct RewindState {
    snapshot: Option<String>,
    baseline_conviction: i32,
    payments: i32,
}

#[derive(Clone, Serialize, Deserialize)]
struct Game {
    version: u8,
    #[serde(default)]
    hero: Hero,
    #[serde(default)]
    journey: Journey,
    name: String,
    wizard: bool,
    look: usize,
    depth: usize,
    pos: [i32; 2],
    prev: [i32; 2],
    heading: usize,
    level: i32,
    silver: i32,
    bank: i32,
    wealth: i32,
    food: i32,
    water: i32,
    bandages: i32,
    weapon: i32,
    armor: i32,
    cloak: i32,
    bells: usize,
    training: [i32; 3],
    turn: u32,
    minutes: u64,
    heat: i32,
    fatigue: i32,
    #[serde(default)]
    casts: Vec<u64>,
    health: Damage,
    conviction: i32,
    rng: u64,
    foe: Option<Foe>,
    #[serde(default)]
    foes: Vec<Foe>,
    floors: Vec<Floor>,
    menu: String,
    ended: bool,
    falls: i32,
    log: Vec<String>,
    #[serde(default)]
    rewind: RewindState,
    #[serde(default)]
    slept_idle: bool,
    #[serde(skip)]
    maps: Vec<Vec<String>>,
    #[serde(skip)]
    dice: VecDeque<i32>,
}

fn text(s: &str) -> String {
    s.to_owned()
}

impl Game {
    #[allow(dead_code)]
    fn new(name: String, wizard: bool, look: usize, seed: u64) -> Self {
        Self::new_path(
            name,
            if wizard {
                PathId::Wizard
            } else {
                PathId::Fighter
            },
            look,
            seed,
        )
    }

    fn new_path(name: String, path: PathId, look: usize, seed: u64) -> Self {
        let mut g = Self {
            version: 4,
            hero: Hero::for_path(path),
            journey: Journey {
                path: path.id().into(),
                visits: vec!['I'],
                ..Default::default()
            },
            name,
            wizard: path.role() == Role::Adept,
            look,
            depth: 0,
            pos: [1, 1],
            prev: [1, 1],
            heading: 1,
            level: 1,
            silver: 12,
            bank: 0,
            wealth: 1,
            food: 4,
            water: 4,
            bandages: 1,
            weapon: 0,
            armor: 0,
            cloak: 0,
            bells: 0,
            training: [0; 3],
            turn: 0,
            minutes: 480,
            heat: 100,
            fatigue: 0,
            casts: Vec::new(),
            health: Damage::default(),
            conviction: 3,
            rng: seed,
            foe: None,
            foes: Vec::new(),
            floors: vec![Floor::default(); 21],
            menu: String::new(),
            ended: false,
            falls: 0,
            log: vec![],
            rewind: RewindState::default(),
            slept_idle: false,
            maps: floors(),
            dice: VecDeque::new(),
        };
        g.discover();
        g
    }

    fn valid(&self) -> bool {
        self.version == 4
            && self.hero.valid()
            && (1..=6).contains(&self.wealth)
            && self.bank >= 0
            && self.bank <= 900_000_000
            && PathId::from_str(&self.journey.path) == Some(self.hero.path)
            && self.journey.last_news <= 20
            && (0..=4).contains(&self.cloak)
            && self.depth <= 20
            && self.bells <= 20
            && self.depth <= self.bells + 1
            && self
                .foe
                .as_ref()
                .is_none_or(|f| f.kind < SPECIES.len() && (1..=20).contains(&f.level))
            && self.heading < 4
            && self.floors.len() == 21
            && self.floors.iter().all(|floor| {
                floor
                    .foe
                    .as_ref()
                    .is_none_or(|f| f.kind < SPECIES.len() && (1..=20).contains(&f.level))
            })
            && (0..=4).contains(&self.weapon)
            && (0..=4).contains(&self.armor)
            && self.tile() != '#'
            && self.look <= 10
            && (1..=20).contains(&self.level)
    }

    fn map(&self) -> &[String] {
        &self.maps[self.depth]
    }

    fn tile(&self) -> char {
        at(self.map(), self.pos)
    }

    #[cfg(test)]
    pub fn queue_rolls(&mut self, values: &[i32]) {
        for &v in values {
            self.dice.push_back(v.clamp(1, 20));
        }
    }

    fn roll(&mut self) -> i32 {
        if let Some(fixed) = self.dice.pop_front() {
            return fixed;
        }
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng >> 32) % 20 + 1) as i32
    }

    fn capture_checkpoint(&mut self) {
        let mut snap = self.clone();
        snap.rewind = RewindState::default();
        if let Ok(raw) = serde_json::to_string(&snap) {
            self.rewind = RewindState {
                snapshot: Some(raw),
                baseline_conviction: self.conviction,
                payments: 0,
            };
        }
    }

    fn clear_checkpoint(&mut self) {
        self.rewind.snapshot = None;
    }

    /// Trungeon D106/D110 Post-Result Conviction Rewind:
    /// Restores checkpoint world state while retaining the CURRENT advanced RNG
    /// and persistent rewind payment count against the checkpoint baseline!
    pub fn perform_rewind(&mut self) -> String {
        if self.hero.ironbell {
            return text("Ironbell Mode allows no Rewind. Stand fast!");
        }
        let Some(raw) = self.rewind.snapshot.clone() else {
            return text("Nothing to rewind to.");
        };
        let baseline = self.rewind.baseline_conviction;
        let prev_payments = self.rewind.payments;
        if self.conviction < 1 || baseline - prev_payments < 1 {
            return text("Alas! Not enough Conviction to go back.");
        }
        let Ok(mut restored) = serde_json::from_str::<Game>(&raw) else {
            return text("Alas, that moment could not be restored.");
        };
        let current_rng = self.rng;
        let current_dice = self.dice.clone();
        let current_rev = self.journey.revision;
        restored.maps = floors();
        restored.rng = current_rng; // D110: keep advanced RNG for fresh rolls!
        restored.dice = current_dice;
        restored.journey.revision = current_rev;
        let new_payments = prev_payments + 1;
        restored.conviction = (baseline - new_payments).max(0);
        restored.rewind = RewindState {
            snapshot: Some(raw),
            baseline_conviction: baseline,
            payments: new_payments,
        };
        restored
            .log
            .push(text("— Conviction Rewind! Last deed undone —"));
        *self = restored;
        format!(
            "Time ticks back a beat! Conviction left: {}.",
            self.conviction
        )
    }

    fn discover(&mut self) {
        let p = self.pos;
        let d = self.depth;
        let range = if self.hero.background.night_vision() { 4 } else { 3 };
        let mut seen = vec![p];
        for h in 0..4 {
            let mut q = p;
            for _ in 0..if h == self.heading { range } else { 1 } {
                q = step(q, h);
                seen.push(q);
                if at(self.map(), q) == '#' || (at(self.map(), q) == 'G' && !self.floors[d].gate) {
                    break;
                }
            }
        }
        let memory = &mut self.floors[d].seen;
        for v in seen {
            if !memory.contains(&v) {
                memory.push(v)
            }
        }
    }

    fn clock(&mut self, mins: u64) {
        let before = self.minutes / 1440;
        self.minutes += mins;
        self.hero.casting.check_abstinence(self.minutes);
        for _ in before..self.minutes / 1440 {
            // Daily midnight: bank payday + True20 +1 Conviction up to max + reset daily talks!
            self.payday();
            let cap = self.max_conviction();
            if self.conviction < cap {
                self.conviction += 1;
            }
            for r in &mut self.hero.residents {
                r.talked_today = false;
            }
            self.hero.busked_today = false;
        }
    }

    fn advance(&mut self) {
        self.turn += 1;
        let minutes = if self.depth > 0 && self.tile() == 'Z' {
            1
        } else if self.foe.is_some() {
            1
        } else {
            10
        };
        self.clock(minutes);
        if self.depth > 0 {
            self.slept_idle = false;
            self.journey.travel += 1;
            self.weather(minutes as u32);
        }
        if self.depth == 0 {
            return;
        }
        if self.journey.travel % 20 == 0 {
            if self.food > 0 {
                self.food -= 1;
            } else {
                self.fatigue = (self.fatigue + 1).min(4);
                self.log
                    .push(format!("Thy belly growls! Fatigue {}/4.", self.fatigue));
            }
        }
        if self.journey.travel % 14 == 0 {
            if self.water > 0 {
                self.water -= 1;
            } else {
                self.fatigue = (self.fatigue + 1).min(4);
                self.log
                    .push(format!("Thirst bites thee! Fatigue {}/4.", self.fatigue));
            }
        }
        let chill = self.chill();
        self.heat = (self.heat - chill).max(0);
        if self.heat == 0 && self.turn % 4 == 0 {
            let save = self.roll();
            let (_, rec) = self.health.save_detailed(save, self.tough(), 0, true);
            self.push_roll(rec);
        }
    }

    fn chill(&self) -> i32 {
        if self.temperature() >= 40 {
            return 0;
        }
        let resist = i32::from(self.has_feature(Feature::ElementalResistance)) * 2
            + i32::from(self.has_feature(Feature::BodyControl))
            + i32::from(self.has_feature(Feature::Trailblazer));
        let ironbell_chill = i32::from(self.hero.ironbell);
        (1 + (self.depth as i32 - 1) / 4
            + ironbell_chill
            - self.cloak
            - resist
            - (self.training[2] + 2) / 3
            - i32::from(self.floors[self.depth].lit) * 2)
            .max(1)
    }

    fn power_cost(&self) -> bool {
        self.fatigue < 3 && !self.health.disabled && !self.health.unconscious
    }

    /// Legacy compatibility wrapper -> routes to authentic True20 Revised fatigue check!
    #[allow(dead_code)]
    fn power(&mut self) -> String {
        let p = if self.hero.path == PathId::Cleric {
            PowerId::Cure
        } else {
            PowerId::FireShaping
        };
        if let Some(rec) = self.cast_fatigue_check(p) {
            self.casts.push(self.minutes);
            format!(
                "Will {}+{:?} vs {}  |  fatigue {}/4",
                rec.die, rec.modifier, rec.dc, self.fatigue
            )
        } else {
            format!("fatigue {}/4", self.fatigue)
        }
    }

    fn arrive(&mut self, d: usize) {
        self.hero.danger = 0;
        self.hero.active_scene = None;
        self.depth = d;
        self.journey.lost = false;
        if d == 0 {
            self.warm();
        } else {
            self.slept_idle = false;
        }
        self.pos = find(self.map(), 'S');
        self.prev = self.pos;
        self.heading = if d == 0 { 0 } else { 1 };
        self.menu.clear();
        self.discover();
    }

    fn rescue(&mut self) -> String {
        self.foe = None;
        self.foes.clear();
        self.hero.active_scene = None;
        let loss = self.silver - self.silver / 2;
        self.silver -= loss;
        self.falls += 1;
        self.arrive(0);
        self.pos = [1, 1];
        self.heading = 1;
        self.clock(1440);
        self.restore();
        self.discover();
        self.menu = "Rescue".into();
        format!(
            "Alas! The night porter dragged thee home. Lost {loss} silver and a day. Thy bank is safe."
        )
    }

    fn restore(&mut self) {
        self.health = Damage::default();
        self.journey.bruises = 0;
        self.warm();
        self.heat = 100;
        self.fatigue = 0;
        self.hero.casting.strain = 0;
        self.hero.casting.last_fatiguing_minute = None;
        self.conviction = self.max_conviction();
    }

    fn hint(&self) -> String {
        let d = self.depth;
        let f = &self.floors[d];
        let s = match self.tile() {
            'Q' => "A brass note. Press E to read of a lost soul.",
            'W' if d == 0 => "Frozen Canal  /  Cold mist under the bridge. Press E to look.",
            'W' => "A white lamp burns here.",
            'Z' => "Black ice! Step off fast before thy toes freeze!",
            'N' if d == 0 => "Bell-Ringer's Row  /  Frozen bells over every door. Press E to talk.",
            'N' => "A warm nook. Rest thee here.",
            'I' => "Lantern Inn  /  Hugh tends the fire. East: Shrine. South: Kindling & Co.",
            'H' => "Shrine of the Thaw  /  Elin keeps the bells. South: Market & Well.",
            'P' => "Kindling & Co.  /  Garrick's shop. East: Market. South: Canal.",
            'A' => "Counting Vault  /  Maren guards thy coin. West: Market.",
            'M' => "Market Square  /  Hal yells the news. Press E to chat. South: Well.",
            'G' if d == 0 => "Watchpost  /  Captain Bram keeps the watch book. Press E to talk.",
            'G' => "The grille is up! Go north to the stair.",
            'Y' => "Guild Alley  /  Press E to find Vex. Mind thy purse at night!",
            'V' if d == 0 && !self.hero.stronghouse_raided => {
                "Stronghouse  /  Iron door and a Watchman outside. Press E to scout it."
            }
            'V' if d == 0 => "Stronghouse  /  The vault sits empty and quiet.",
            'S' if d == 0 => "The Well  /  Press E to go down into the twenty floors.",
            'S' => "Stair up one floor. Wait here to hunt foes.",
            'K' if d == 1 => "East to the hearth. Follow thy compass to the bell.",
            'K' => "The warden is down! Go grab this floor's bell.",
            'J' if d == 1 => "Frozen rope goes south. A fountain sings east.",
            'J' => "A rope knot points to the warden. Check thy map!",
            'F' if !f.drank => {
                return format!(
                    "Saint of {}  /  Water ripples here. Press E to drink?",
                    SAINTS[(d - 1) % 14]
                )
            }
            'F' => "Cool spring water flows. Press E to drink & clear Fatigue.",
            'B' if self.bells >= d => {
                "Empty stand. Find the lift, or pull thy return cord."
            }
            'B' if !f.cleared => "Sealed tight! Beat or talk past the warden first.",
            'B' => "A silver bell hangs by a thread. Take it?",
            'L' if !f.gate => "Pull this chain to call the lift!",
            'L' => "Pull the chain to climb. Every fifth runs straight home.",
            'U' if !f.lit => "Cold hearth! Light it to warm this floor.",
            'U' => "Warm coals! Toast thy chilly hands here.",
            'V' if !f.cache => "A brass box in the ice! Grab it?",
            'O' if !self.hero.finds[d] => "A shiny keepsake sits here! Take it?",
            'C' => "Clawed stone. Foes hunt here.",
            'D' if !f.riddle => "Two bells guard a lock. Press E to look.",
            'R' => "A brass mirror shows strange halls. Peer in?",
            _ if d == 0 => {
                "Hearthcross  /  Inn NW • Shrine N • Market C • Well S • Shop W • Bank E"
            }
            _ if self.heat == 0 => "Thou art freezing! Find a fire or pull thy return cord!",
            _ if self.bells >= d => {
                "Thy bell tugs homeward. Find the lift or pull thy return cord."
            }
            _ if f.cleared => "The warden's key hums. Go find the bell!",
            _ => "Beat the warden, take the bell, head home.",
        };
        text(s)
    }

    fn walk(&mut self, back: bool) -> String {
        let d = self.depth;
        let q = step(self.pos, self.heading + if back { 2 } else { 0 });
        let tile = at(self.map(), q);
        if tile == '#' {
            return text("Thou hast found a wall.");
        }
        if d > 0 && tile == 'G' && !self.floors[d].gate {
            return text("A locked grille blocks the stair. Find the chain!");
        }
        self.prev = self.pos;
        self.pos = q;
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        if d == 0 {
            if "IHAPSMGWNYV".contains(tile) && !self.journey.visits.contains(&tile) {
                self.journey.visits.push(tile);
            }
            // Nighttime alley mugging chance when stepping onto Guild Alley 'Y' after dusk!
            let hour = (self.minutes / 60) % 24;
            let night = !(6..20).contains(&hour);
            if tile == 'Y' && night && !self.hero.resolved_scenes.contains(&"town_alley_muggers".into()) {
                if let Some(scene) = town_scene_for_tile('Y', hour, self.bells, self.hero.stronghouse_raided, self.hero.town_threat) {
                    self.hero.active_scene = Some(scene);
                    self.menu = "Scene".into();
                    return text("Hark! Footsteps block Guild Alley. Knives glint!");
                }
            }
            return self.hint();
        }
        if matches!(tile, 'S' | 'F' | 'U' | 'B' | 'J' | 'R' | 'W') {
            self.journey.lost = false;
        }
        if tile == 'Q' {
            self.journey.leads[d] = true;
        }
        let f = &mut self.floors[d];
        match tile {
            'K' if !f.cleared => {
                self.hero.danger = 0;
                let foe = f.foe.take().unwrap_or_else(|| Foe::new(d as i32, true));
                let intel = foe.is_intelligent();
                self.begin_duel(foe, Vec::new());
                return text(if intel {
                    "The warden bars thy way! Fight, cast, talk, or run."
                } else {
                    "The warden bars thy way! Fight, guard, or run."
                });
            }
            'C' if !f.side => {
                self.hero.danger = 0;
                f.side = true;
                let foe = Foe::new(d as i32, false);
                self.begin_duel(foe, Vec::new());
                return text("An outcast bursts from the ice!");
            }
            'X' if !f.trap.contains(&q) => {
                f.trap.push(q);
                let mut roll = self.roll_check();
                let bonus = self.reflex() + self.skill_total(SkillId::Search) / 2;
                let mut ok = roll + bonus >= 13;
                if !ok && self.has_feature(Feature::SecondChanceTraps) {
                    roll = self.roll();
                    ok = roll + bonus >= 13;
                }
                self.push_roll(RollRecord::new(
                    "Glass Stair Trap",
                    roll,
                    bonus,
                    13,
                    ok,
                    if ok { "Dodged!" } else { "Spun & chilled" },
                    format!("Reflex+Search/2 {bonus:+}"),
                ));
                if !ok {
                    self.heading = (self.heading + 2) % 4;
                    self.heat = (self.heat - 24).max(0);
                    return text(
                        "Whoops! A glass stair spins thee around! (-24 warmth)",
                    );
                }
                return text("Click! Thou leapest clear of a glass trap.");
            }
            'T' => {
                f.folded = true;
                self.journey.lost = true;
                self.pos = find(self.map(), 'L');
                self.heading = 0;
                return text(
                    "A bell rings backwards! Thou wakest by the lift chain.",
                );
            }
            _ => {}
        }
        self.patrol(false).unwrap_or_else(|| self.hint())
    }

    fn open(&mut self, menu: &str) -> String {
        if self.depth == 0 {
            if let Some(res) = ResidentId::from_tile(self.tile()) {
                self.resident_mut(res).met = true;
            }
        }
        self.menu = menu.into();
        self.hint()
    }

    fn interact(&mut self) -> String {
        let d = self.depth;
        if d == 0 {
            match self.tile() {
                'I' => return self.open("Inn"),
                'H' => return self.open("Shrine"),
                'P' => return self.open("Shop"),
                'A' => return self.open("Bank"),
                'S' => return self.open("Lift"),
                'M' | 'W' | 'G' | 'Y' | 'V' | 'N' => {
                    if let Some(res) = ResidentId::from_tile(self.tile()) {
                        self.resident_mut(res).met = true;
                    }
                    let hour = (self.minutes / 60) % 24;
                    if let Some(scene) = town_scene_for_tile(
                        self.tile(),
                        hour,
                        self.bells,
                        self.hero.stronghouse_raided,
                        self.hero.town_threat,
                    ) {
                        if !self.hero.resolved_scenes.contains(&scene.id) {
                            let prompt = scene.prompt.clone();
                            self.hero.active_scene = Some(scene);
                            self.menu = "Scene".into();
                            return prompt;
                        }
                    }
                    return self.hint();
                }
                _ => return self.hint(),
            }
        }
        match self.tile() {
            'O' => self.treasure(),
            'S' => self.open("Lift"),
            'B' if self.bells >= d => self.hint(),
            'B' if self.floors[d].cleared => {
                self.bells = d;
                self.silver += 8 + d as i32;
                if d % 4 == 0 {
                    self.wealth += 1;
                }
                self.menu = "Bell".into();
                text(LINES[d])
            }
            'F' if !self.floors[d].drank => {
                self.floors[d].drank = true;
                self.warm();
                self.water += 2;
                self.health.recover();
                self.fatigue = 0;
                self.health.unconscious = false;
                self.heat = 100;
                let bonus = match (d - 1) % 4 {
                    0 => {
                        self.conviction = (self.conviction + 1).min(self.max_conviction() + 2);
                        "+1 Conviction!"
                    }
                    1 => {
                        self.bank += 10;
                        "+10 silver in thy bank!"
                    }
                    2 => {
                        self.food += 3;
                        "+3 apples bob up!"
                    }
                    _ => {
                        self.bandages += 1;
                        "+1 bandage!"
                    }
                };
                format!("Huzzah! Warm again, Fatigue cleared & healed a wound. {bonus}")
            }
            'F' => {
                self.fatigue = 0;
                self.health.unconscious = false;
                self.water = self.water.max(1);
                text("Cool spring water washes thy tiredness away! (Fatigue cleared)")
            }
            'Q' => {
                self.journey.leads[d] = true;
                self.open("Post")
            }
            'W' if self.journey.choices[d] == 0 => self.open("Lamp"),
            'W' => self.open("After"),
            'N' => {
                self.heat = 100;
                self.journey.cold = 0;
                text("A cozy nook! Thy fingers thaw at last.")
            }
            'L' => {
                self.journey.lost = false;
                self.floors[d].gate = true;
                self.open("Lift")
            }
            'U' if !self.floors[d].lit => self.open("Hearth"),
            'U' => {
                self.heat = 100;
                text("Warm coals! Thou art toasty again.")
            }
            'V' if !self.floors[d].cache => {
                self.floors[d].cache = true;
                let n = 18 + d as i32;
                self.silver += n;
                self.bandages += 1;
                format!("Huzzah! Thou findest {n} silver and a bandage.")
            }
            'D' if !self.floors[d].riddle => self.open("Echo"),
            'R' => {
                for c in ['S', 'K', 'B', 'F', 'U'] {
                    let p = find(self.map(), c);
                    if !self.floors[d].seen.contains(&p) {
                        self.floors[d].seen.push(p);
                    }
                }
                text("Five spots pop onto thy map. No directions, though.")
            }
            _ => self.hint(),
        }
    }

    fn resolve_scene(&mut self, choice_id: &str) -> String {
        let Some(scene) = self.hero.active_scene.clone() else {
            self.menu.clear();
            return self.hint();
        };
        let Some(choice) = scene.choices.iter().find(|c| c.id == choice_id).cloned() else {
            return text("Prithee, pick one of the choices!");
        };

        // Check power eligibility first
        if let Some(power) = choice.power {
            if !self.knows_power(power) {
                return format!("Thou needest the power {} for that.", power.name());
            }
            if power.fatiguing() && !self.power_cost() {
                return text("Alas, thou art too tired to cast right now.");
            }
        }
        if let Some(skill) = choice.skill {
            if !self.can_use_skill(skill) {
                return format!(
                    "Thou needest {} training (or Expertise).",
                    skill.name()
                );
            }
        }

        // Special cost checks for item/silver scene options
        if choice.id == "calm_ration" && self.food < 1 {
            return text("Alas, thy pack is out of food.");
        }
        if choice.id == "barnaby_buy" && self.silver < 12 {
            return text("Thou needest 12 silver for Barnaby's bundle.");
        }

        self.slept_idle = false;
        self.clock(10);
        let mut passed = true;
        if let Some(power) = choice.power {
            let _ = self.cast_fatigue_check(power);
            let die = self.roll_check();
            let bonus = self.power_bonus(power);
            passed = die + bonus >= choice.dc;
            self.push_roll(RollRecord::new(
                power.name(),
                die,
                bonus,
                choice.dc,
                passed,
                if passed { "Succeeded" } else { "Failed" },
                format!("Power {bonus:+}"),
            ));
        } else if let Some(skill) = choice.skill {
            let die = self.roll_check();
            let bonus = self.skill_total(skill);
            passed = die + bonus >= choice.dc;
            self.push_roll(RollRecord::new(
                skill.name(),
                die,
                bonus,
                choice.dc,
                passed,
                if passed { "Succeeded" } else { "Failed" },
                format!("{} {bonus:+}", skill.name()),
            ));
        }

        // Clear scene & record completion
        self.hero.active_scene = None;
        self.menu.clear();

        // Combat triggers (direct or caught failing a risky crime!)
        let trigger_combat = matches!(
            choice.id.as_str(),
            "patrol_bounty" | "fight_muggers" | "heist_force" | "kestrel2_duel"
        ) || (!passed
            && matches!(
                choice.id.as_str(),
                "loot" | "fence_raid" | "heist_stealth" | "hunter_sleight" | "kestrel_pick"
            ));

        if trigger_combat {
            if let Some(kind) = scene.hostile_kind {
                let count = scene.hostile_count.max(1);
                let lvl = (self.level.min(5)).max(1);
                let primary = Foe::spawn(kind, lvl, false);
                let mut pack = Vec::new();
                for _ in 1..count {
                    pack.push(Foe::spawn(kind, lvl, false));
                }
                self.begin_duel(primary, pack);
                if scene.id == "town_stronghouse" {
                    self.hero.stronghouse_raided = true;
                    self.silver += 20;
                }
                if scene.id == "recurring_kestrel_1" {
                    self.hero.kestrel_stage = 1;
                } else if scene.id == "recurring_kestrel_2" {
                    self.hero.kestrel_stage = 2;
                }
                if !self.hero.resolved_scenes.contains(&scene.id) {
                    self.hero.resolved_scenes.push(scene.id.clone());
                }
                return format!(
                    "Hark! {} draws steel!",
                    self.foe.as_ref().unwrap().name
                );
            }
        }

        if !self.hero.resolved_scenes.contains(&scene.id) {
            self.hero.resolved_scenes.push(scene.id.clone());
        }

        let mut outcome = if passed {
            match choice.id.as_str() {
                "expose" | "truth" => {
                    self.hero.reputation += 1;
                    self.hero.peddler_exposed = true;
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    self.resident_mut(ResidentId::Hal).attitude =
                        self.resident_mut(ResidentId::Hal).attitude.shift(1);
                    text("Thou exposest the rigged scales! The cheat flees! (+1 Reputation, -1 Threat)")
                }
                "market_perform" => {
                    self.silver += 12;
                    self.hero.reputation += 1;
                    self.hero.peddler_exposed = true;
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    self.resident_mut(ResidentId::Hal).attitude =
                        self.resident_mut(ResidentId::Hal).attitude.shift(1);
                    text("Thy song steals the crowd from the con! (+12s, +1 Rep, -1 Threat)")
                }
                "shakedown" => {
                    self.silver += 14;
                    self.hero.reputation -= 1;
                    text("He slips thee 14 silver with shaking hands. (-1 Reputation)")
                }
                "gossip" => {
                    let next_floor = (self.bells + 1).min(20);
                    let w = Foe::new(next_floor as i32, true);
                    self.record_assessed(w.kind);
                    format!(
                        "Hal whispers: 'Floor {next_floor} hath {}. Weakest save: {}!'",
                        w.name,
                        if w.will <= w.reflex && w.will <= w.fort {
                            "Will"
                        } else if w.reflex <= w.fort {
                            "Reflex"
                        } else {
                            "Fortitude"
                        }
                    )
                }
                "treat" | "cure" | "warm" => {
                    self.hero.reputation += 1;
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    self.silver += 10;
                    self.resident_mut(ResidentId::Bram).attitude =
                        self.resident_mut(ResidentId::Bram).attitude.shift(1);
                    text("Toren's hands thaw! He gives thee 10 silver and tells Bram. (+1 Reputation, -1 Threat)")
                }
                "loot" => {
                    self.silver += 16;
                    self.hero.reputation -= 1;
                    text("Thou swipest his silver seal! (+16s, -1 Reputation)")
                }
                "diplomacy" => {
                    self.silver += 12;
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    self.resident_mut(ResidentId::Bram).attitude =
                        self.resident_mut(ResidentId::Bram).attitude.shift(1);
                    text("Bram nods and pays thee 12 silver for the tip. (-1 Threat)")
                }
                "bluff" => {
                    self.silver += 8;
                    text("Bram buys thy tale and spills the Stronghouse guard times! (+8s)")
                }
                "intimidate_muggers" => {
                    self.hero.reputation += 1;
                    self.hero.muggings_stopped += 1;
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    self.silver += 6;
                    text("Thy glare scares both thugs off! One drops 6 silver. (+1 Rep, -1 Threat)")
                }
                "bluff_muggers" | "stealth_muggers" => {
                    self.hero.town_threat = (self.hero.town_threat - 1).max(0);
                    text("The thugs run into the fog! Thou walkest on. (-1 Threat)")
                }
                "fence_deal" => {
                    self.bandages += 1;
                    self.hero.consumables.smoke_bomb += 1;
                    self.resident_mut(ResidentId::Vex).attitude =
                        self.resident_mut(ResidentId::Vex).attitude.shift(1);
                    text("Vex grins and tosses thee a bandage, a Smoke Bomb, and Stronghouse tips.")
                }
                "fence_mind" => {
                    self.silver += 15;
                    text("Thou readest Vex's mind and findest his loose brick! (+15s)")
                }
                "fence_raid" => {
                    self.silver += 22;
                    text("Vex raises his hands and slides thee 22 silver.")
                }
                "heist_stealth" => {
                    self.hero.stronghouse_raided = true;
                    self.silver += 40;
                    self.bandages += 2;
                    self.hero.consumables.thieves_picks += 1;
                    text("Quiet as snow! Thou crackest the box: +40s, 2 bandages & Thieves' Picks!")
                }
                "heist_return" => {
                    self.hero.stronghouse_raided = true;
                    self.hero.reputation += 2;
                    self.hero.town_threat = (self.hero.town_threat - 2).max(0);
                    self.silver += 15;
                    text("Huzzah! Thou givest the stolen goods back! (+2 Rep, -2 Threat, +15s)")
                }
                "comfort" => {
                    self.hero.reputation += 1;
                    self.conviction = (self.conviction + 1).min(self.max_conviction() + 1);
                    text("Widow Martha smiles and rings a tiny bell for thee. (+1 Rep, +1 Conviction)")
                }
                "craft_bell" => {
                    self.food += 1;
                    self.hero.consumables.warming_draught += 1;
                    self.silver += 10;
                    text("The fixed fork rings clear! Martha gives thee bread, Warming Draught & 10s.")
                }
                "arcana_bell" => {
                    self.journey.omen = true;
                    text("The frozen bells hum! Next foe's guard is wide open. (+2 Insight)")
                }
                "martha_heart" => {
                    self.hero.reputation += 2;
                    self.conviction = (self.conviction + 1).min(self.max_conviction() + 1);
                    self.hero.consumables.warming_draught += 1;
                    text("Heart Shaping eases Martha's sorrow! (+2 Rep, +1 Conviction, +1 Warming Draught)")
                }
                // Recurring Dungeon Characters (Kestrel, Trapped Watch Patrol, Old Barnaby)!
                "kestrel_partner" => {
                    self.hero.kestrel_stage = 1;
                    self.hero.kestrel_ally = true;
                    self.silver += 12;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) { self.floors[self.depth].seen.push(bell); }
                    text("Kestrel shakes thy hand! 'Deal!' (+12s, Bell marked; see her on Floor 8!)")
                }
                "kestrel_outwit" => {
                    self.hero.kestrel_stage = 1;
                    self.hero.kestrel_ally = false;
                    self.silver += 20;
                    self.hero.consumables.alchemists_fire += 1;
                    text("Kestrel runs the wrong way! Thou grabbest +20s and Alchemist's Fire.")
                }
                "kestrel_pick" => {
                    self.hero.kestrel_stage = 1;
                    self.hero.kestrel_ally = false;
                    self.silver += 16;
                    self.hero.consumables.smoke_bomb += 1;
                    text("Quick fingers! Thou nabbest her Smoke Bomb and 16 silver.")
                }
                "patrol_climb" | "patrol_disable" | "patrol_med" => {
                    self.hero.town_threat = (self.hero.town_threat - 2).max(0);
                    self.hero.reputation += 2;
                    self.silver += 18;
                    self.resident_mut(ResidentId::Bram).attitude = self.resident_mut(ResidentId::Bram).attitude.shift(1);
                    if choice.id == "patrol_disable" {
                        self.hero.consumables.antitoxin += 1;
                    } else if choice.id == "patrol_med" {
                        self.hero.consumables.warming_draught += 1;
                    }
                    text("Huzzah! Aldric's patrol gets home safe! (-2 Threat, +2 Rep, +18s)")
                }
                "kestrel2_coop" => {
                    self.hero.kestrel_stage = 2;
                    self.hero.kestrel_ally = true;
                    self.silver += 28;
                    self.hero.reputation += 1;
                    self.hero.consumables.alchemists_fire += 1;
                    text("Together ye haul the stash! (+28s, +1 Alchemist's Fire, +1 Rep)")
                }
                "kestrel2_stealth" => {
                    self.hero.kestrel_stage = 2;
                    self.silver += 18;
                    text("Quiet as snow, thou sneakest past Kestrel's crew with 18 silver!")
                }
                "barnaby_buy" | "barnaby_craft" => {
                    if choice.id == "barnaby_buy" { self.silver -= 12; }
                    self.hero.consumables.alchemists_fire += 1;
                    self.hero.consumables.warming_draught += 1;
                    self.hero.consumables.antitoxin += 1;
                    self.bandages += 2;
                    self.heat = 100;
                    text("Barnaby packs thy belt: Alchemist's Fire, Warming Draught, Antitoxin & 2 Bandages!")
                }
                "barnaby_haggle" => {
                    self.hero.consumables.warming_draught += 1;
                    self.hero.consumables.smoke_bomb += 1;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) { self.floors[self.depth].seen.push(bell); }
                    text("Barnaby laughs! He gives thee Warming Draught, Smoke Bomb & marks the Bell!")
                }
                "kestrel3_gift" => {
                    self.hero.kestrel_stage = 3;
                    self.silver += 35;
                    self.hero.reputation += 2;
                    self.hero.consumables.alchemists_fire += 1;
                    self.hero.consumables.warming_draught += 1;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) { self.floors[self.depth].seen.push(bell); }
                    text("Kestrel gives thee her bag! (+35s, Alchemist's Fire, Warming Draught, +2 Rep, Bell marked)")
                }
                "kestrel3_truth" => {
                    self.hero.kestrel_stage = 3;
                    self.silver += 25;
                    self.journey.omen = true;
                    self.conviction = (self.conviction + 1).min(self.max_conviction() + 1);
                    text("Kestrel shares the Kobold King's trick! (+2 Insight, +1 Conviction, +25s)")
                }
                // Dungeon multi-dimensional social & skill-utility scenes!
                "calm_diplomacy" | "calm_perform" | "calm_light" | "calm_ration" => {
                    if choice.id == "calm_ration" {
                        self.food -= 1;
                    }
                    if choice.id == "calm_perform" {
                        self.conviction = (self.conviction + 1).min(self.max_conviction() + 1);
                    }
                    self.hero.reputation += 1;
                    self.bank += 12;
                    if choice.id == "calm_light" {
                        let stair = find(self.map(), 'S');
                        if !self.floors[self.depth].seen.contains(&stair) {
                            self.floors[self.depth].seen.push(stair);
                        }
                    }
                    text("Little Mara takes thy hand to the lift! (+1 Rep, +12 banked silver)")
                }
                "span_jump" => {
                    self.silver += 18;
                    self.hero.consumables.alchemists_fire += 1;
                    text("Clean jump! Thou grabbest +18s and an Alchemist's Fire.")
                }
                "cistern_swim" => {
                    self.silver += 22;
                    self.hero.consumables.warming_draught += 1;
                    text("Brr! Bold dive! Thou findest +22s and a Warming Draught.")
                }
                "cistern_craft" => {
                    self.silver += 12;
                    self.journey.omen = true;
                    text("Sparks fly! Thy blade rings sharp! (+2 Insight next fight, +12s)")
                }
                "cistern_survival" => {
                    self.silver += 16;
                    self.heat = (self.heat + 20).min(100);
                    text("Thou turnest the icy stream aside! (+16s, +20 warmth)")
                }
                "leave_child" | "span_skip" => text("Thou walkest on into the frost."),
                "hunter_sense" => {
                    self.silver += 15;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) {
                        self.floors[self.depth].seen.push(bell);
                    }
                    text("Thou spottest the wire! Corin marks the Bell and pays 15s.")
                }
                "hunter_bluff" => {
                    self.silver += 18;
                    self.bandages += 1;
                    text("Corin flees! He drops 18 silver and a bandage.")
                }
                "hunter_sleight" => {
                    self.silver += 22;
                    text("Sly fingers lift his box key! (+22s)")
                }
                "hunter_diplomacy" => {
                    self.silver += 10;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) {
                        self.floors[self.depth].seen.push(bell);
                    }
                    text("Corin unhooks the wire. Ye split 10s, and he marks the Bell.")
                }
                "delver_medicine" | "delver_cure" => {
                    self.hero.reputation += 1;
                    self.journey.omen = true;
                    let bell = find(self.map(), 'B');
                    if !self.floors[self.depth].seen.contains(&bell) {
                        self.floors[self.depth].seen.push(bell);
                    }
                    text("The scout perks up and shares the Warden's weak spot! (+2 Insight, Bell marked, +1 Rep)")
                }
                "delver_rob" => {
                    self.silver += 20;
                    self.bandages += 1;
                    self.hero.reputation -= 2;
                    text("Fie! Thou robbest his purse (+20s, +1 bandage) and walkest away. (-2 Rep)")
                }
                "span_climb" => {
                    self.silver += 16;
                    text("Good grip! Thou crossest the icy ledge for 16 silver.")
                }
                "span_disable" | "span_move" => {
                    self.silver += 18;
                    self.bandages += 1;
                    text("Dry boots and full hands! (+18s, +1 bandage)")
                }
                _ => text("Huzzah! That went thy way."),
            }
        } else {
            match choice.id.as_str() {
                "span_climb" => {
                    self.heat = (self.heat - 20).max(0);
                    text("Splash! Thy boot hits icy water (-20 warmth). Empty hands.")
                }
                "hunter_sense" | "hunter_bluff" => {
                    self.heat = (self.heat - 12).max(0);
                    text("Snap! A blast of frost hits thee (-12 warmth). Corin runs off laughing.")
                }
                _ => text("Alas, that fell short."),
            }
        };

        if passed {
            if let Some(note) = self.award_nature(choice.virtue, choice.vice, &scene.id) {
                outcome.push_str(&format!(" {note}"));
            }
        }
        outcome
    }

    fn resident_talk(&mut self, approach: &str) -> String {
        let Some(res_id) = ResidentId::from_tile(self.tile()) else {
            return text("Nobody is here to talk to. Just cold air.");
        };
        self.slept_idle = false;
        let current_att = self.resident_mut(res_id).attitude;
        let talked = self.resident_mut(res_id).talked_today;
        if talked && approach != "gather" {
            return format!(
                "{} smiles: 'Enough talk for today! Come back after midnight.'",
                res_id.name()
            );
        }
        match approach {
            "diplomacy" => {
                let dc = current_att.improve_dc();
                let die = self.roll_check();
                let bonus = self.skill_total(SkillId::Diplomacy) + self.reputation() / 2;
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    format!("Diplomacy ({})", res_id.name()),
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Attitude improved" } else { "Unchanged" },
                    format!("Diplomacy+Rep {bonus:+}"),
                ));
                let r = self.resident_mut(res_id);
                r.talked_today = true;
                if ok {
                    r.attitude = r.attitude.shift(1);
                    if res_id == ResidentId::Garrick && r.attitude >= Attitude::Friendly {
                        r.discount = true;
                    }
                    let att = r.attitude.name();
                    format!(
                        "{} warms to thee! (Attitude: {att}){}",
                        res_id.name(),
                        if res_id == ResidentId::Garrick && att != "Indifferent" {
                            " Gear 15% off!"
                        } else {
                            ""
                        }
                    )
                } else {
                    format!("{} nods politely, unmoved.", res_id.name())
                }
            }
            "gather" => {
                let next_floor = (self.bells + 1).min(20);
                let die = self.roll_check();
                let bonus = self.skill_total(SkillId::GatherInfo) + self.reputation() / 2;
                let dc = 12;
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    "Gather Info",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Clue gained" } else { "No news" },
                    format!("GatherInfo+Rep {bonus:+}"),
                ));
                self.clock(10);
                if ok {
                    let w = Foe::new(next_floor as i32, true);
                    self.record_assessed(w.kind);
                    format!(
                        "{} whispers: 'Floor {next_floor} ({}) hath {} — watch for {}!'",
                        res_id.name(),
                        TITLES[next_floor],
                        w.name,
                        w.trait_kind().name()
                    )
                } else {
                    format!("{} shrugs: 'Only cold wind today.'", res_id.name())
                }
            }
            "perform" => {
                if self.hero.busked_today {
                    return text("Thou hast sung today already. Try again after midnight!");
                }
                self.hero.busked_today = true;
                let die = self.roll_check();
                let perf = self.skill_total(SkillId::Perform);
                let dc = 12;
                let ok = die + perf >= dc;
                self.push_roll(RollRecord::new(
                    "Perform (Busking)",
                    die,
                    perf,
                    dc,
                    ok,
                    if ok { "Crowd cheers!" } else { "Polite claps" },
                    format!("Perform {perf:+}"),
                ));
                self.clock(20);
                if ok {
                    let tips = 8 + self.level + (die + perf - dc) / 2;
                    self.silver += tips;
                    let r = self.resident_mut(res_id);
                    r.attitude = r.attitude.shift(1);
                    format!("Huzzah! Thy song warms the square! +{tips} silver & {}'s Attitude rises!", res_id.name())
                } else {
                    self.silver += 3;
                    text("A few smiles and 3 silver in thy cap.")
                }
            }
            _ => text("Pick diplomacy, gather, or perform."),
        }
    }

    fn shop(&mut self, cmd: &str) -> String {
        if let Some(i) = heroes::KEYS.iter().position(|&s| s == cmd) {
            return self.buy(i);
        }
        if let Some(sub) = cmd.strip_prefix("talk ") {
            return self.resident_talk(sub);
        }
        let (price, label) = match cmd {
            "supplies" => (3, "3 rations & 3 waters"),
            "bandage" => (4, "a bandage"),
            "alchemists_fire" => (8, "Alchemist's Fire"),
            "antitoxin" => (6, "Antitoxin"),
            "warming_draught" => (7, "Warming Draught"),
            "thieves_picks" => (10, "Thieves' Picks (+2 Disable)"),
            "smoke_bomb" => (8, "Smoke Bomb"),
            _ => return text("Already at max!"),
        };
        if self.silver < price {
            return text("Thou dost need more silver. Check thy bank!");
        }
        self.silver -= price;
        match cmd {
            "supplies" => {
                self.food += 3;
                self.water += 3;
            }
            "alchemists_fire" => self.hero.consumables.alchemists_fire += 1,
            "antitoxin" => self.hero.consumables.antitoxin += 1,
            "warming_draught" => self.hero.consumables.warming_draught += 1,
            "thieves_picks" => self.hero.consumables.thieves_picks += 1,
            "smoke_bomb" => self.hero.consumables.smoke_bomb += 1,
            _ => self.bandages += 1,
        }
        format!("Bought {label} for {price} silver.")
    }

    fn service(&mut self, cmd: &str) -> String {
        let d = self.depth;
        if cmd == "close" {
            self.menu.clear();
            self.hero.active_scene = None;
            return self.hint();
        }
        if self.menu == "Scene" {
            return self.resolve_scene(cmd);
        }
        if let Some(sub) = cmd.strip_prefix("talk ") {
            return self.resident_talk(sub);
        }
        match (self.menu.as_str(), cmd) {
            ("Lamp", "mercy" | "money") => self.story(cmd == "mercy"),
            ("Shop", _) => self.shop(cmd),
            ("Inn", "rest") => {
                let cost = self.silver.min(3);
                self.silver -= cost;
                self.restore();
                self.food = self.food.max(2);
                self.water = self.water.max(2);
                let mins = 1440 - self.minutes % 1440 + 480;
                if self.slept_idle {
                    // Close the infinite free-sleep bank compound-interest exploit!
                    self.minutes += mins;
                    self.hero.casting.check_abstinence(self.minutes);
                    for r in &mut self.hero.residents {
                        r.talked_today = false;
                    }
                    self.menu.clear();
                    return format!(
                        "Morning! Rested for {cost} silver. (Go explore to earn bank interest.)"
                    );
                }
                self.slept_idle = true;
                self.clock(mins);
                self.menu.clear();
                format!(
                    "Good morrow! Rested for {cost} silver. Thy bank paid out!"
                )
            }
            ("Bank", "deposit") => {
                self.clear_checkpoint();
                let amount = self.silver.min((900_000_000 - self.bank).max(0));
                self.bank += amount;
                self.silver -= amount;
                text("Thy purse is safe!")
            }
            ("Bank", "withdraw") => {
                self.clear_checkpoint();
                self.silver += self.bank;
                self.bank = 0;
                text("Thou takest all thy silver.")
            }
            ("Bank", "ten") => {
                self.clear_checkpoint();
                let n = self.bank.min(10);
                self.silver += n;
                self.bank -= n;
                format!("Took {n} silver.")
            }
            ("Shrine", "end") if self.bells == 20 && !self.ended => {
                self.ended = true;
                self.menu = "Dawn".into();
                text("Huzzah! After a hundred years, the town hears birds sing!")
            }
            ("Shrine", "advance" | "advance 0" | "advance 1" | "might" | "ward" | "lore")
                if self.level <= self.bells as i32 && self.level < 20 =>
            {
                let need = self.hunt_goal();
                if self.hero.hunts < need {
                    return format!(
                        "Hunt {} more foes! Wait at a stair to draw them out.",
                        need - self.hero.hunts
                    );
                }
                self.hero.hunts -= need;
                let idx = match cmd {
                    "might" => Some(0),
                    "ward" => Some(1),
                    "lore" => Some(2),
                    _ => None,
                };
                if let Some(i) = idx {
                    self.training[i] += 1;
                    self.journey.vows.push(cmd.into());
                }
                self.level += 1;
                let mut unlocked = self.hero.path.level_schedule()[(self.level - 2) as usize];
                if cmd == "advance 1" {
                    if let Some((_, alt)) = self.hero.path.milestone_options(self.level) {
                        unlocked = alt;
                        self.hero.milestone_picks.retain(|(lv, _)| *lv != self.level);
                        self.hero.milestone_picks.push((self.level, alt));
                    }
                }
                self.restore();
                format!(
                    "Huzzah! Level {} {}! Got {} — {}",
                    self.level,
                    self.hero.path.name(),
                    unlocked.name(),
                    unlocked.summary()
                )
            }
            ("Lift", "town") if self.express() => self.ascend(),
            ("Lift", "up") if d > 0 => self.ascend(),
            ("Lift", _) if cmd.starts_with("floor ") => {
                let dest = cmd[6..].parse::<usize>().unwrap_or(0);
                if (d > 0 && dest != d + 1) || dest == 0 || dest > (self.bells + 1).min(20) {
                    return text("Alas, the lift cannot reach that floor.");
                }
                self.arrive(dest);
                if dest == 1 {
                    text("Three steps east. Turn south at the rope. Find the warden!")
                } else {
                    self.hint()
                }
            }
            ("Hearth", "fire") if self.knows_power(PowerId::FireShaping) && self.power_cost() => {
                let receipt = self
                    .cast_fatigue_check(PowerId::FireShaping)
                    .map(|r| r.summary())
                    .unwrap_or_default();
                self.casts.push(self.minutes);
                self.silver += 4;
                self.ignite();
                format!("Fire Shaping melts out 4 silver! {receipt}")
            }
            ("Hearth", "crank") => {
                self.clock(60);
                self.ignite();
                text("One hour cranking! The hearth roars and ice backs off.")
            }
            ("Echo", "high" | "low") => {
                self.floors[d].riddle = true;
                self.menu.clear();
                let truth_auto = self.knows_power(PowerId::TruthReading) && self.hero.casting.mind_active(self.minutes);
                if truth_auto || (cmd == "low") == LOCKS[d - 1].3 {
                    self.conviction = (self.conviction + 2).min(self.max_conviction() + 2);
                    self.bank += 12;
                    text("Huzzah! The lock sings! (+2 Conviction, +12 banked silver)")
                } else {
                    self.heading = (self.heading + 2) % 4;
                    self.fatigue = (self.fatigue + 1).min(4);
                    text("Brr! A cold hiss! (+1 Fatigue) Thou turnest away.")
                }
            }
            ("Return", "recall") => {
                let cost = self.silver / 4;
                self.silver -= cost;
                let msg = self.ascend();
                format!("Paid {cost} silver. {msg}")
            }
            _ => text("Thou canst not pick that."),
        }
    }

    fn ignite(&mut self) {
        self.floors[self.depth].lit = true;
        self.warm();
        self.heat = 100;
        self.fatigue = (self.fatigue - 1).max(0);
        self.menu.clear();
    }

    fn action(&mut self, cmd: &str) -> String {
        if cmd == "conviction rewind" {
            return self.perform_rewind();
        }
        if let Some(sub) = cmd.strip_prefix("conviction ") {
            return self.spend_conviction(sub);
        }
        if self.foe.is_some() {
            return self.fight(cmd);
        }
        if !self.menu.is_empty() {
            return self.service(cmd);
        }
        if let Some(pname) = cmd.strip_prefix("cast ") {
            if let Some(power) = PowerId::from_str(pname) {
                return self.activate_field_power(power);
            }
            return text("Unknown power.");
        }
        if let Some(item) = cmd.strip_prefix("use ") {
            return self.use_consumable(item);
        }
        match cmd {
            "left" | "right" => {
                self.heading = (self.heading + if cmd == "left" { 3 } else { 1 }) % 4;
                self.hint()
            }
            "forward" | "back" => self.walk(cmd == "back"),
            "use" => self.interact(),
            "wait" if self.depth > 0 => self.rest_turn(),
            "inspect" => self.hint(),
            "stealth" if self.depth > 0 => {
                let die = self.roll_check();
                let bonus = self.skill_total(SkillId::Stealth);
                let dc = 12 + self.depth as i32 / 3;
                let ok = die + bonus >= dc;
                self.push_roll(RollRecord::new(
                    "Stealth",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok { "Hidden (+Ambush)" } else { "Footsteps echo" },
                    format!("Stealth {bonus:+}"),
                ));
                if ok {
                    self.hero.danger = 0;
                    self.journey.omen = true;
                    text("Thou fadest into shadow! Patrols clear; next foe is Flat-footed.")
                } else {
                    text("Crunch! Thy boots squeak on the ice.")
                }
            }
            "search" if self.depth > 0 => {
                let die = self.roll_check();
                let bonus = self
                    .skill_total(SkillId::Search)
                    .max(self.skill_total(SkillId::DisableDevice));
                let dc = 12 + self.depth as i32 / 4;
                let ok = die + bonus >= dc;
                let mut disarmed = 0;
                if ok {
                    for y in -2..=2 {
                        for x in -2..=2 {
                            let q = [self.pos[0] + x, self.pos[1] + y];
                            if at(self.map(), q) == 'X' && !self.floors[self.depth].trap.contains(&q) {
                                self.floors[self.depth].trap.push(q);
                                disarmed += 1;
                            }
                            if at(self.map(), q) != '#' && !self.floors[self.depth].seen.contains(&q) {
                                self.floors[self.depth].seen.push(q);
                            }
                        }
                    }
                }
                self.push_roll(RollRecord::new(
                    "Search / Disarm",
                    die,
                    bonus,
                    dc,
                    ok,
                    if ok {
                        format!("{disarmed} traps disarmed")
                    } else {
                        "Nothing found".into()
                    },
                    format!("Search/Disable {bonus:+}"),
                ));
                if ok {
                    format!("Sharp eyes! Halls mapped and {disarmed} traps disarmed.")
                } else {
                    text("Naught but cold stone and frost.")
                }
            }
            _ if cmd.starts_with("visit ") && cmd.len() == 7 => {
                self.quick_trip(cmd.as_bytes()[6] as char)
            }
            "talent" if self.depth > 0 => match self.role() {
                Role::Adept => {
                    let p = if self.knows_power(PowerId::LightShaping) {
                        PowerId::LightShaping
                    } else if self.knows_power(PowerId::SenseMinds) {
                        PowerId::SenseMinds
                    } else if self.knows_power(PowerId::Cure) && !self.health.is_sound() {
                        PowerId::Cure
                    } else if self.knows_power(PowerId::SecondSight) {
                        PowerId::SecondSight
                    } else {
                        PowerId::Ward
                    };
                    let msg = self.activate_field_power(p);
                    if p.fatiguing() && self.power_cost() {
                        self.casts.push(self.minutes);
                    }
                    msg
                }
                Role::Warrior => {
                    // Warrior Brace — NO Adept casting fatigue!
                    self.journey.guard = true;
                    self.heat = (self.heat + 20).min(100);
                    self.clock(10);
                    text("Warrior's Brace! (+5 next Defense, +20 warmth)")
                }
                Role::Expert => {
                    // Expert Scout/Stealth — clears patrol pressure & disarms nearby traps!
                    let die = self.roll_check();
                    let bonus = self
                        .skill_total(SkillId::Stealth)
                        .max(self.skill_total(SkillId::Search));
                    let ok = die + bonus >= 12;
                    self.push_roll(RollRecord::new(
                        "Scout Ahead",
                        die,
                        bonus,
                        12,
                        ok,
                        if ok { "Scouted & Hidden" } else { "Spotted" },
                        format!("Stealth/Search {bonus:+}"),
                    ));
                    if ok {
                        self.hero.danger = 0;
                        self.journey.omen = true;
                        for y in -2..=2 {
                            for x in -2..=2 {
                                let q = [self.pos[0] + x, self.pos[1] + y];
                                if at(self.map(), q) != '#'
                                    && !self.floors[self.depth].seen.contains(&q)
                                {
                                    self.floors[self.depth].seen.push(q);
                                }
                            }
                        }
                        text("Thou sneakest ahead. Halls mapped! Next foe is Flat-footed.")
                    } else {
                        text("Crunch! Loose gravel gives thee away.")
                    }
                }
            },
            "recall" if self.depth > 0 => self.open("Return"),
            "heal" if self.bandages > 0 && !self.health.is_sound() => {
                self.bandages -= 1;
                let die = self.roll_check();
                let med = self.skill_total(SkillId::Medicine);
                let ok = die + med >= 15;
                self.health.recover();
                if ok {
                    self.health.recover();
                    self.push_roll(RollRecord::new(
                        "Medicine",
                        die,
                        med,
                        15,
                        true,
                        "Great bandage! (2 healed)",
                        format!("Medicine {med:+}"),
                    ));
                    format!("Fine Medicine! Healed two wounds ({}).", self.health.label())
                } else {
                    format!("Thou bindest thy worst wound ({}).", self.health.label())
                }
            }
            "heal" => text("No wounds to bind, or out of bandages."),
            _ => self.hint(),
        }
    }

    fn apply(&mut self, cmd: &str) -> String {
        // Capture Conviction rewind checkpoint before committed gameplay commands
        if cmd != "conviction rewind"
            && !cmd.starts_with("conviction ")
            && !matches!(cmd, "left" | "right" | "inspect" | "close")
        {
            self.capture_checkpoint();
        }
        self.journey.last_action = cmd.into();
        let mut msg = self.action(cmd);
        self.journey.revision += 1;
        if self.health.dying {
            msg = self.rescue();
        }
        self.discover();
        if !matches!(cmd, "left" | "right" | "forward" | "back" | "close") || self.foe.is_some() {
            self.log.push(msg.clone());
        }
        if self.log.len() > 16 {
            self.log.drain(..self.log.len() - 16);
        }
        self.journey.last_result = msg.clone();
        msg
    }

    fn view(&self, msg: String) -> Value {
        let mut obj = serde_json::to_value(self).unwrap();
        let o = obj.as_object_mut().unwrap();
        o.remove("floors");
        o.remove("rng");
        o.remove("rewind");
        o.insert("sheet".into(), self.sheet());
        o.insert("extra".into(), self.extra_view());
        o.insert(
            "can_rewind".into(),
            json!(!self.hero.ironbell
                && self.rewind.snapshot.is_some()
                && self.conviction >= 1
                && self.rewind.baseline_conviction - self.rewind.payments >= 1),
        );
        o.insert("foe_count".into(), json!(usize::from(self.foe.is_some()) + self.foes.len()));
        o.insert("initiative".into(), serde_json::to_value(&self.hero.initiative).unwrap_or(Value::Null));
        o.insert("boss_phase".into(), json!(self.foe.as_ref().map(|f| f.boss_phase).unwrap_or(0)));
        let mut foe_roster = Vec::new();
        if let Some(f) = &self.foe {
            foe_roster.push(json!({"idx": 0, "name": f.name, "level": f.level, "status": f.track.label(), "active": true}));
        }
        for (i, fl) in self.foes.iter().enumerate() {
            foe_roster.push(json!({"idx": i + 1, "name": fl.name, "level": fl.level, "status": fl.track.label(), "active": false}));
        }
        o.insert("foes_list".into(), json!(foe_roster));
        let scene_val = if let Some(sc) = &self.hero.active_scene {
            let enriched_choices: Vec<Value> = sc
                .choices
                .iter()
                .map(|ch| {
                    let mut v = serde_json::to_value(ch).unwrap_or(Value::Null);
                    let (skill_name, power_name, trained, trained_only, can_use, bonus) =
                        if let Some(pw) = ch.power {
                            let known = self.knows_power(pw);
                            let b = if known { self.power_bonus(pw) } else { 0 };
                            (None, Some(pw.name()), known, true, known, b)
                        } else if let Some(sk) = ch.skill {
                            let tr = self.skill_ranks(sk) > 0;
                            let to = sk.trained_only();
                            let cu = !to || tr;
                            let b = self.skill_total(sk);
                            (Some(sk.name()), None, tr, to, cu, b)
                        } else {
                            (None, None, true, false, true, 0)
                        };
                    let chance_pct = if !can_use {
                        0
                    } else if ch.dc <= 0 {
                        100
                    } else {
                        ((21 - (ch.dc - bonus)).clamp(0, 20)) * 5
                    };
                    let more_info = if let Some(pn) = power_name {
                        if can_use {
                            format!(
                                "{}\n\nPower: {} (Known)\nThy bonus: {:+} vs DC {}  →  {}% chance",
                                ch.detail, pn, bonus, ch.dc, chance_pct
                            )
                        } else {
                            format!(
                                "{}\n\nPower: {} — THOU DOST NOT KNOW THIS POWER.\nPick another way, or earn it on an Adept path!",
                                ch.detail, pn
                            )
                        }
                    } else if let Some(sn) = skill_name {
                        let status = if trained {
                            "Trained"
                        } else if trained_only {
                            "UNTRAINED (Trained-Only! Cannot use)"
                        } else {
                            "Untrained (usable with ability score only)"
                        };
                        if can_use {
                            format!(
                                "{}\n\nSkill: {} ({})\nThy bonus: {:+} vs DC {}  →  {}% chance",
                                ch.detail, sn, status, bonus, ch.dc, chance_pct
                            )
                        } else {
                            format!(
                                "{}\n\nSkill: {} ({})\nThou needest training in {} (or Expert's Expertise!) to try this.",
                                ch.detail, sn, status, sn
                            )
                        }
                    } else {
                        format!("{}\n\nNo die roll needed (100% certain).", ch.detail)
                    };
                    if let Some(m) = v.as_object_mut() {
                        m.insert("skill_name".into(), json!(skill_name));
                        m.insert("power_name".into(), json!(power_name));
                        m.insert("trained".into(), json!(trained));
                        m.insert("trained_only".into(), json!(trained_only));
                        m.insert("can_use".into(), json!(can_use));
                        m.insert("bonus".into(), json!(bonus));
                        m.insert("chance_pct".into(), json!(chance_pct));
                        m.insert("more_info".into(), json!(more_info));
                    }
                    v
                })
                .collect();
            let mut sv = serde_json::to_value(sc).unwrap_or(Value::Null);
            if let Some(sm) = sv.as_object_mut() {
                sm.insert("choices".into(), json!(enriched_choices));
            }
            sv
        } else {
            Value::Null
        };
        o.insert("scene".into(), scene_val);
        let d = self.depth;
        if d > 0 {
            o.insert("warden_kind".into(), json!(Foe::new(d as i32, true).kind));
        }
        for (k, v) in json!({
            "map": self.map(),
            "floor": self.floors[d],
            "title": TITLES[d],
            "tile": self.tile(),
            "x": self.pos[0],
            "y": self.pos[1],
            "phase": if self.foe.is_some() { "Duel" } else if self.menu == "Scene" { "Parley" } else { "Walk" },
            "condition": self.health.label(),
            "attack": self.attack(),
            "defense": self.defence(),
            "tough": self.tough(),
            "fatigue_name": crate::rules::fatigue_label(self.fatigue),
            "power": self.power_cost(),
            "chill": self.chill(),
            "msg": msg,
        })
        .as_object()
        .unwrap()
        {
            o.insert(k.clone(), v.clone());
        }
        obj
    }
}

struct Save(PathBuf);
impl Save {
    fn read(&self) -> Option<Game> {
        let mut g: Game = serde_json::from_slice(&fs::read(&self.0).ok()?).ok()?;
        g.maps = floors();
        if g.version == 1 {
            g.version = 2;
            g.journey.path = text(if g.wizard { "wizard" } else { "fighter" });
            g.journey.visits.push('I');
            for floor in &mut g.floors {
                floor.seen.retain(|p| p[0] >= 0 && p[1] >= 0);
            }
        }
        if g.version == 2 {
            g.version = 3;
            g.hero = Hero::start(g.wizard);
            if g.bells >= g.level as usize {
                g.hero.hunts = g.hunt_goal();
            }
        }
        if g.version == 3 {
            g.version = 4;
            let p = PathId::from_str(&g.journey.path).unwrap_or(if g.wizard {
                PathId::Wizard
            } else {
                PathId::Fighter
            });
            g.hero.path = p;
            g.journey.path = p.id().into();
            if g.hero.residents.is_empty() {
                g.hero.residents = social::default_residents();
            }
            // If player was standing in the old 5x5 town, place safely at the Lantern Inn
            if g.depth == 0 && at(&g.maps[0], g.pos) == '#' {
                g.pos = [1, 1];
                g.prev = [1, 1];
            }
        }
        g.valid().then_some(g)
    }

    fn load_with_backup(&self) -> Option<Game> {
        let hero = self.read()?;
        let bytes = fs::read(&self.0).ok()?;
        let old = serde_json::from_slice::<Value>(&bytes).ok()?["version"].as_u64()?;
        if old < 4 {
            let archive = self.0.with_extension(match old {
                1 => "before-1.0.json",
                2 => "before-1.1.json",
                _ => "before-2.0.json",
            });
            if !archive.exists() {
                let mut backup = fs::File::create_new(archive).ok()?;
                backup.write_all(&bytes).ok()?;
                backup.sync_all().ok()?;
            }
        }
        Some(hero)
    }

    fn write(&self, g: &Game) -> io::Result<()> {
        let tmp = self.0.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec(g)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(tmp, &self.0)
    }
}

fn main() -> io::Result<()> {
    let first_arg = std::env::args_os().nth(1).expect("save directory");
    if first_arg == "--audit-md" {
        print!("{}", paths::format_utility_audit_md());
        return Ok(());
    }
    let root = PathBuf::from(first_arg);
    fs::create_dir_all(&root)?;
    let mut active: Option<(Save, Game)> = None;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let cmd = line.trim();
        if cmd == "quit" {
            break;
        }
        let slot = |i: usize| Save(root.join(format!("hero-{i}.json")));
        let mut parts = cmd.split_whitespace();
        let verb = parts.next().unwrap_or("");
        let answer = if verb == "slots" {
            let list: Vec<_> = (1..=3)
                .map(|i| match slot(i).read() {
                    Some(g) => format!(
                        "{}  •  {}  /  Lv {}  /  {} bells",
                        g.name,
                        g.hero.path.name(),
                        g.level,
                        g.bells
                    ),
                    None if slot(i).0.exists() => text("Broken save"),
                    None => String::new(),
                })
                .collect();
            json!({"slots": list})
        } else if verb == "preview" {
            let path = PathId::from_str(parts.next().unwrap_or("fighter")).unwrap_or(PathId::Fighter);
            if let Some(hero) = Hero::draft_path(path, parts.next().unwrap_or("")) {
                let mut g = Game::new_path(String::new(), path, 0, 1);
                g.hero = hero;
                json!({
                    "sheet": g.sheet(),
                    "attack": g.attack(),
                    "defense": g.defence(),
                    "tough": g.tough(),
                })
            } else {
                json!({"error": "Invalid draft"})
            }
        } else {
            let mut msg = None;
            if matches!(verb, "new" | "forge" | "load") {
                let i = parts
                    .next()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0);
                let save = slot(i);
                let game = if !(1..=3).contains(&i) {
                    None
                } else if verb == "load" {
                    save.load_with_backup()
                } else {
                    let path = PathId::from_str(parts.next().unwrap_or("fighter"))
                        .unwrap_or(PathId::Fighter);
                    let look = parts
                        .next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(path.default_look())
                        .min(10);
                    let hero = if verb == "forge" {
                        Hero::custom_path(path, parts.next().unwrap_or(""))
                    } else {
                        Some(Hero::for_path(path))
                    };
                    let name: String = parts
                        .collect::<Vec<_>>()
                        .join(" ")
                        .chars()
                        .take(16)
                        .collect();
                    let seed = if std::env::args_os().nth(2).is_some_and(|v| v == "--trial") {
                        338
                    } else {
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_nanos() as u64
                    };
                    hero.map(|hero| {
                        let mut g = Game::new_path(
                            if name.is_empty() { text("Ash") } else { name },
                            path,
                            look,
                            seed,
                        );
                        g.hero = hero;
                        g
                    })
                };
                active = game.map(|g| (save, g));
            } else if let Some((_, g)) = &mut active {
                msg = Some(if let Some(payload) = cmd.strip_prefix('@') {
                    let (rev, action) = payload.split_once(' ').unwrap_or(("", ""));
                    match rev.parse::<u64>() {
                        Ok(n) if n == g.journey.revision => g.apply(action),
                        Ok(n)
                            if n.checked_add(1) == Some(g.journey.revision)
                                && action == g.journey.last_action =>
                        {
                            g.journey.last_result.clone()
                        }
                        _ => text("Old order skipped. Thou art up to date."),
                    }
                } else {
                    g.apply(cmd)
                });
            }
            if let Some((save, g)) = &active {
                let prompt = msg.unwrap_or_else(|| {
                    if !g.menu.is_empty() && !g.journey.last_result.is_empty() {
                        return g.journey.last_result.clone();
                    }
                    if g.foe.is_some() {
                        text("Back to the fight!")
                    } else {
                        g.hint()
                    }
                });
                let mut view = g.view(prompt);
                if let Err(e) = save.write(g) {
                    view["msg"] = json!(format!("SAVE FAILED: {e}"));
                    view["save_failed"] = json!(true);
                }
                view
            } else {
                json!({"error": "Could not load this hero."})
            }
        };
        writeln!(out, "{answer}")?;
        out.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
