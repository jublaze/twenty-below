mod data;
mod descent;
use descent::*;
mod heroes;
mod rules;
use data::*;
use heroes::Hero;
use rules::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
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
    floors: Vec<Floor>,
    menu: String,
    ended: bool,
    falls: i32,
    log: Vec<String>,
    #[serde(skip)]
    maps: Vec<Vec<String>>,
}
fn text(s: &str) -> String {
    s.to_owned()
}
impl Game {
    fn new(name: String, wizard: bool, look: usize, seed: u64) -> Self {
        let mut g = Self {
            version: 3,
            hero: Hero::start(wizard),
            journey: Journey {
                path: text(if wizard { "wizard" } else { "fighter" }),
                visits: vec!['I'],
                ..Default::default()
            },
            name,
            wizard,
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
            floors: vec![Floor::default(); 21],
            menu: String::new(),
            ended: false,
            falls: 0,
            log: vec![],
            maps: floors(),
        };
        g.discover();
        g
    }
    fn valid(&self) -> bool {
        self.version == 3
            && self.hero.valid()
            && (1..=6).contains(&self.wealth)
            && self.bank >= 0
            && self.bank <= 900_000_000
            && self.journey.path == if self.wizard { "wizard" } else { "fighter" }
            && self.journey.last_news <= 20
            && (0..=4).contains(&self.cloak)
            && self.depth <= 20
            && self.bells <= 20
            && self.depth <= self.bells + 1
            && self
                .foe
                .as_ref()
                .is_none_or(|f| f.kind < 19 && (1..=20).contains(&f.level))
            && self.heading < 4
            && self.floors.len() == 21
            && self.floors.iter().all(|floor| {
                floor
                    .foe
                    .as_ref()
                    .is_none_or(|f| f.kind < 19 && (1..=20).contains(&f.level))
            })
            && (0..=4).contains(&self.weapon)
            && (0..=4).contains(&self.armor)
            && self.tile() != '#'
            && self.look <= 4
            && (1..=20).contains(&self.level)
    }
    fn map(&self) -> &[String] {
        &self.maps[self.depth]
    }
    fn tile(&self) -> char {
        at(self.map(), self.pos)
    }
    fn roll(&mut self) -> i32 {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng >> 32) % 20 + 1) as i32
    }
    fn discover(&mut self) {
        let p = self.pos;
        let d = self.depth;
        let mut seen = vec![p];
        for h in 0..4 {
            let mut q = p;
            for _ in 0..if h == self.heading { 3 } else { 1 } {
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
        for _ in before..self.minutes / 1440 {
            self.payday()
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
            self.journey.travel += 1;
            self.weather(minutes as u32);
        }
        if self.depth == 0 {
            return;
        }
        if self.journey.travel % 20 == 0 {
            if self.food > 0 {
                self.food -= 1
            } else {
                self.fatigue = (self.fatigue + 1).min(4)
            }
        }
        if self.journey.travel % 14 == 0 {
            if self.water > 0 {
                self.water -= 1
            } else {
                self.fatigue = (self.fatigue + 1).min(4)
            }
        }
        let chill = self.chill();
        self.heat = (self.heat - chill).max(0);
        if self.heat == 0 && self.turn % 4 == 0 {
            let save = self.roll();
            self.health.save(save, self.tough(), 0);
        }
    }
    fn chill(&self) -> i32 {
        if self.temperature() >= 40 {
            return 0;
        }
        (1 + (self.depth as i32 - 1) / 4
            - self.cloak
            - (self.training[2] + 2) / 3
            - i32::from(self.floors[self.depth].lit) * 2)
            .max(1)
    }
    fn tough(&self) -> i32 {
        self.scores()[2]
            + if self.wizard { 0 } else { 2 }
            + self.armor * 2
            + (self.training[1] + 2) / 3
    }
    fn defence(&self) -> i32 {
        10 + self.scores()[1]
            + self.hero.shield
            + i32::from(self.hero.feat == 0)
            + self.level * 3 / 4
            + self.training[1] / 2
            - self.health.penalty()
            - self.fatigue
    }
    fn attack(&self) -> i32 {
        1 + self.scores()[1] + self.combat_base() + self.weapon / 2 + (self.training[0] + 2) / 3
            - self.health.penalty()
            - self.fatigue
    }
    fn power_cost(&self) -> bool {
        self.fatigue < 3 && !self.health.disabled
    }
    fn power(&mut self) -> String {
        let roll = self.roll();
        let will = self.will() - self.health.penalty();
        self.casts
            .retain(|&time| self.minutes.saturating_sub(time) < 60);
        let dc = 12 + self.level / 2 + self.fatigue + self.casts.len() as i32;
        self.casts.push(self.minutes);
        if roll + will < dc {
            self.fatigue += 1
        }
        format!("Will {roll}+{will} vs {dc}  |  fatigue {}/4", self.fatigue)
    }
    fn arrive(&mut self, d: usize) {
        self.hero.danger = 0;
        self.depth = d;
        self.journey.lost = false;
        if d == 0 {
            self.warm()
        }
        self.pos = find(self.map(), 'S');
        self.prev = self.pos;
        self.heading = if d == 0 { 0 } else { 1 };
        self.menu.clear();
        self.discover()
    }
    fn rescue(&mut self) -> String {
        self.foe = None;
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
        format!("The bell called the night porter. You lost {loss} silver and a day. Your bank is safe.")
    }
    fn restore(&mut self) {
        self.health = Damage::default();
        self.journey.bruises = 0;
        self.warm();
        self.heat = 100;
        self.fatigue = 0;
        self.conviction = self.max_conviction();
    }
    fn fight(&mut self, cmd: &str) -> String {
        if cmd == "retreat" {
            let foe = self.foe.take().unwrap();
            if foe.keeper {
                self.floors[self.depth].foe = Some(foe)
            }
            self.hero.danger = 0;
            self.pos = self.prev;
            self.advance();
            return text("You break away. Warden wounds will last.");
        }
        if cmd == "power" && !self.power_cost() {
            return text("Too weary. Strike, recover or retreat.");
        }
        if cmd == "rally" && self.conviction == 0 {
            return text("Rest at the inn to regain Conviction.");
        }
        if !matches!(cmd, "power" | "attack" | "rally" | "guard") {
            return text("Choose a combat action.");
        }
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        let mut f = self.foe.take().unwrap();
        f.rounds += 1;
        let old_wounds = f.track.wounds;
        let mut summary = String::new();
        let mut block = 0;
        if cmd == "rally" {
            self.conviction -= 1;
            self.health.recover();
            self.fatigue = (self.fatigue - 2).max(0);
            block = 5;
            summary.push_str("Second wind. ")
        } else {
            let power = cmd == "power";
            if power {
                let check = self.power();
                self.log.push(check)
            }
            let fire = power && self.wizard;
            let drive = power && !self.wizard;
            let guard = cmd == "guard";
            if guard {
                block = if self.training[1] >= 3 { 6 } else { 4 }
            }
            let atk = self.attack()
                + if fire {
                    1 + self.scores()[3] + (self.level + 1) / 2
                } else if drive {
                    if self.training[0] >= 3 {
                        0
                    } else {
                        -2
                    }
                } else if guard {
                    -3
                } else {
                    0
                };
            let defense = f.defense
                - f.track.penalty()
                - if std::mem::take(&mut self.journey.omen) {
                    4
                } else {
                    0
                };
            let roll = self.roll();
            summary.push_str(&format!("You {roll}{atk:+} vs {defense}"));
            if hits(roll, atk, defense) {
                let damage = if fire {
                    3 + self.scores()[4]
                        + self.weapon / 2
                        + self.level / 3
                        + if self.training[0] >= 3 { 2 } else { 0 }
                } else {
                    1 + self.scores()[0]
                        + self.weapon
                        + self.training[0] / 3
                        + if drive { 4 } else { 0 }
                };
                let save = f.track.save(
                    self.roll(),
                    f.toughness,
                    damage + if roll == 20 { 3 } else { 0 },
                );
                self.log.push(format!("{summary}   {save}"));
                summary.push_str(&format!("  •  {}", f.track.label()));
                if f.track.disabled || f.track.dying {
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
                        floor.foe = None
                    }
                    self.log.push(summary);
                    return format!(
                        "{} falls. +{loot} silver. {}",
                        f.name,
                        if f.keeper {
                            "Find the silver bell."
                        } else {
                            "Hunt credited. More may come."
                        }
                    );
                }
            } else {
                summary.push_str("  miss")
            }
        }
        if f.track.wounds > old_wounds {
            self.foe = Some(f);
            return format!("{summary}   /   Stunned. No counterattack.");
        }
        let special = f.rounds % 3 == 0 && block == 0;
        if special {
            match f.kind {
                0 | 1 | 3 => {
                    self.silver = (self.silver - 2).max(0);
                    self.log.push(text("Cutpurse: up to 2 silver lost."))
                }
                15 => {
                    self.food = (self.food - 1).max(0);
                    self.log.push(text("Gnaw! A ration is lost."))
                }
                4 | 7 | 8 | 12 | 17 | 18 => {
                    self.fatigue = (self.fatigue + 1).min(4);
                    self.log.push(text("Dread: one fatigue."))
                }
                5 if cmd != "power" => {
                    f.track.recover();
                    self.log.push(text("The troll knits a wound."))
                }
                13 | 14 => {
                    self.heat = (self.heat - 15).max(0);
                    self.log.push(text("The flame steals fifteen warmth."))
                }
                _ => {}
            }
        }
        let roll = self.roll();
        let atk = f.attack - f.track.penalty();
        let defense = self.defence()
            + block
            + if std::mem::take(&mut self.journey.guard) {
                5
            } else {
                0
            };
        if hits(roll, atk, defense) {
            let sav = self.roll();
            let bonus = self.tough();
            let check = self.health.save(
                sav,
                bonus,
                f.damage
                    + if roll == 20 { 3 } else { 0 }
                    + if special && matches!(f.kind, 2 | 6 | 9 | 10 | 11 | 16) {
                        3
                    } else {
                        0
                    },
            );
            self.log
                .push(format!("{} {roll}{atk:+} vs {defense}   {check}", f.name));
            summary.push_str(&format!("    /    Foe hits  •  {check}"));
        } else {
            summary.push_str(&format!("    /    Foe {roll}{atk:+} vs {defense}  miss"))
        }
        self.foe = Some(f);
        summary
    }
    fn hint(&self) -> String {
        let d = self.depth;
        let f = &self.floors[d];
        let s = match self.tile() {
            'Q' => "A brass notice. Read it to learn of a lost soul.",
            'W' => "A white lantern burns here.",
            'Z' => "Black ice! Move off it to escape the killing cold.",
            'N' => "A shelter. Stop here for warmth.",
            'I' => "The Lantern Inn  /  Rest and recover. East to the shrine, south to the shop.",
            'H' => "Shrine of the Thaw  /  Bring a bell to earn a level. South to the square.",
            'P' => "The Kindling Shop  /  Gear and provisions. East to the square.",
            'A' => "The vault  /  Silver here survives a fall. West to the square.",
            'S' if d == 0 => "The well  /  Descend into the ice, or turn north for town.",
            'S' => "The stair climbs one floor. Wait here to hunt.",
            'K' if d == 1 => "East to the hearth. The brass compass knows the way to the bell.",
            'K' => "The warden has fallen. Find the bell on this floor.",
            'J' if d == 1 => "A frozen rope leads south. A fountain sings to the east.",
            'J' => "A knot in the rope marks the road to the warden. Try your map.",
            'F' if !f.drank => {
                return format!(
                    "Saint of {}  /  Water stirs beneath the stone. Drink?",
                    SAINTS[(d - 1) % 14]
                )
            }
            'F' => "The water has stilled.",
            'B' if self.bells >= d => {
                "An empty plinth. Find the lift, or use the return cord on your map."
            }
            'B' if !f.cleared => "A knot seals the bell. Defeat the warden first.",
            'B' => "The silver bell hangs by a single thread. Take it?",
            'L' if !f.gate => "You remember this chain. Pull it to call the lift.",
            'L' => "Pull the chain to climb. Every fifth chain runs home.",
            'G' => "The grille has risen. North to the stair.",
            'U' if !f.lit => "Frost seals the hearth. Light it to warm this floor.",
            'U' => "The embers are still warm. Rest your hands.",
            'V' if !f.cache => "A brass coffer in the ice. Take it?",
            'O' if !self.hero.finds[d] => "A keepsake on a stand. Claim it?",
            'C' => "The stones are clawed. This is a hunting ground.",
            'D' if !f.riddle => "Two bells guard a little lock. Inspect them.",
            'R' => "A brass mirror reflects corridors you have never seen. Look closer?",
            _ if d == 0 => {
                "Hearthcross  /  North shrine  •  East bank  •  South well  •  West shop  •  NW inn"
            }
            _ if self.heat == 0 => "Freezing! Seek a hearth or use a return cord.",
            _ if self.bells >= d => {
                "The bell pulls toward home. Find the lift or use the return cord."
            }
            _ if f.cleared => "The warden's key hums. Seek the bell.",
            _ => "Find the warden, claim the bell, return to the shrine.",
        };
        text(s)
    }
    fn walk(&mut self, back: bool) -> String {
        let d = self.depth;
        let q = step(self.pos, self.heading + if back { 2 } else { 0 });
        let tile = at(self.map(), q);
        if tile == '#' {
            return text("Stone.");
        }
        if tile == 'G' && !self.floors[d].gate {
            return text("A grille blocks the stair. The release hangs beyond it.");
        }
        self.prev = self.pos;
        self.pos = q;
        self.advance();
        if self.health.dying {
            return self.rescue();
        }
        if d == 0 {
            if "IHAPS".contains(tile) && !self.journey.visits.contains(&tile) {
                self.journey.visits.push(tile);
            }
            return self.hint();
        }
        if matches!(tile, 'S' | 'F' | 'U' | 'B' | 'J' | 'R' | 'W') {
            self.journey.lost = false
        }
        if tile == 'Q' {
            self.journey.leads[d] = true
        }
        let f = &mut self.floors[d];
        match tile {
            'K' if !f.cleared => {
                self.hero.danger = 0;
                self.foe = Some(f.foe.take().unwrap_or_else(|| Foe::new(d as i32, true)));
                return text("The warden bars the way. Strike, guard, rally or retreat.");
            }
            'C' if !f.side => {
                self.hero.danger = 0;
                f.side = true;
                self.foe = Some(Foe::new(d as i32, false));
                return text("An outcast breaks from the ice!");
            }
            'X' if !f.trap.contains(&q) => {
                f.trap.push(q);
                let roll = self.roll();
                if roll + self.reflex() + self.skill(1) / 2 < 13 {
                    self.heading = (self.heading + 2) % 4;
                    self.heat = (self.heat - 24).max(0);
                    return text(
                        "A glass stair turns beneath you. Facing reversed. You lose 24 warmth.",
                    );
                }
                return text("A click. You step clear before the glass stair turns.");
            }
            'T' => {
                f.folded = true;
                self.journey.lost = true;
                self.pos = find(self.map(), 'L');
                self.heading = 0;
                return text(
                    "A bell rings backwards. You wake at a chain. Pull it to call the lift.",
                );
            }
            _ => {}
        }
        self.patrol(false).unwrap_or_else(|| self.hint())
    }
    fn open(&mut self, menu: &str) -> String {
        self.menu = menu.into();
        self.hint()
    }
    fn interact(&mut self) -> String {
        let d = self.depth;
        match self.tile() {
            'O' => self.treasure(),
            'I' => self.open("Inn"),
            'H' => self.open("Shrine"),
            'P' => self.open("Shop"),
            'A' => self.open("Bank"),
            'S' => self.open("Lift"),
            'B' if self.bells >= d => self.hint(),
            'B' if self.floors[d].cleared => {
                self.bells = d;
                self.silver += 8 + d as i32;
                if d % 4 == 0 {
                    self.wealth += 1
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
                self.heat = 100;
                let bonus = match (d - 1) % 4 {
                    0 => {
                        self.conviction += 1;
                        "Conviction rises."
                    }
                    1 => {
                        self.bank += 10;
                        "Ten silver ring in the vault."
                    }
                    2 => {
                        self.food += 3;
                        "Three apples float to the surface."
                    }
                    _ => {
                        self.bandages += 1;
                        "The saint offers a bandage."
                    }
                };
                format!("Warmth restored. You recover one injury. {bonus}")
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
                text("A sheltered niche. Thy fingers can feel again.")
            }
            'L' => {
                self.journey.lost = false;
                self.floors[d].gate = true;
                self.open("Lift")
            }
            'U' if !self.floors[d].lit => self.open("Hearth"),
            'U' => {
                self.heat = 100;
                text("The iron holds its heat. Warmth restored.")
            }
            'V' if !self.floors[d].cache => {
                self.floors[d].cache = true;
                let n = 18 + d as i32;
                self.silver += n;
                self.bandages += 1;
                format!("You recover {n} silver and a bandage.")
            }
            'D' if !self.floors[d].riddle => self.open("Echo"),
            'R' => {
                for c in ['S', 'K', 'B', 'F', 'U'] {
                    let p = find(self.map(), c);
                    if !self.floors[d].seen.contains(&p) {
                        self.floors[d].seen.push(p)
                    }
                }
                text("Five landmarks appear on your map. The mirror gives no directions.")
            }
            _ => self.hint(),
        }
    }
    fn shop(&mut self, cmd: &str) -> String {
        if let Some(i) = heroes::KEYS.iter().position(|&s| s == cmd) {
            return self.buy(i);
        }
        let (price, label) = match cmd {
            "supplies" => (3, "3 rations and 3 waters"),
            "bandage" => (4, "a bandage"),
            _ => return text("Already at maximum."),
        };
        if self.silver < price {
            return text("You need more silver. Check the bank.");
        }
        self.silver -= price;
        match cmd {
            "supplies" => {
                self.food += 3;
                self.water += 3
            }
            _ => self.bandages += 1,
        }
        format!("Bought {label} for {price} silver.")
    }
    fn service(&mut self, cmd: &str) -> String {
        let d = self.depth;
        if cmd == "close" {
            self.menu.clear();
            return self.hint();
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
                self.clock(1440 - self.minutes % 1440 + 480);
                self.menu.clear();
                format!(
                    "A new morning. Restored for {cost} silver. The bank has your daily income."
                )
            }
            ("Bank", "deposit") => {
                let amount = self.silver.min((900_000_000 - self.bank).max(0));
                self.bank += amount;
                self.silver -= amount;
                text("Your purse is safe.")
            }
            ("Bank", "withdraw") => {
                self.silver += self.bank;
                self.bank = 0;
                text("You empty your account.")
            }
            ("Bank", "ten") => {
                let n = self.bank.min(10);
                self.silver += n;
                self.bank -= n;
                format!("Withdrew {n} silver.")
            }
            ("Shrine", "end") if self.bells == 20 && !self.ended => {
                self.ended = true;
                self.menu = "Dawn".into();
                text("For the first time in a century, the town hears birdsong.")
            }
            ("Shrine", "might" | "ward" | "lore")
                if self.level <= self.bells as i32 && self.level < 20 =>
            {
                let need = self.hunt_goal();
                if self.hero.hunts < need {
                    return format!(
                        "Hunt {} more wanderers. Wait at a dungeon stair to draw them out.",
                        need - self.hero.hunts
                    );
                }
                self.hero.hunts -= need;
                let i = match cmd {
                    "might" => 0,
                    "ward" => 1,
                    _ => 2,
                };
                self.training[i] += 1;
                self.journey.vows.push(cmd.into());
                self.level += 1;
                self.restore();
                format!("Level {}. Your vows are remembered.", self.level)
            }
            ("Lift", "town") if self.express() => self.ascend(),
            ("Lift", "up") if d > 0 => self.ascend(),
            ("Lift", _) if cmd.starts_with("floor ") => {
                let dest = cmd[6..].parse::<usize>().unwrap_or(0);
                if (d > 0 && dest != d + 1) || dest == 0 || dest > (self.bells + 1).min(20) {
                    return text("The lift cannot reach that floor.");
                }
                self.arrive(dest);
                if dest == 1 {
                    text("Three steps east. At the rope, turn south. Seek the warden.")
                } else {
                    self.hint()
                }
            }
            ("Hearth", "fire") if self.wizard && self.power_cost() => {
                let receipt = self.power();
                self.silver += 4;
                self.ignite();
                format!("Fire Shaping frees four silver in the grate. {receipt}")
            }
            ("Hearth", "crank") => {
                self.clock(60);
                self.ignite();
                text("One hour at the crank. The hearth flares and the ice retreats.")
            }
            ("Echo", "high" | "low") => {
                self.floors[d].riddle = true;
                self.menu.clear();
                if (cmd == "low") == LOCKS[d - 1].3 {
                    self.conviction += 2;
                    self.bank += 12;
                    text("The lock sings. Two Conviction and twelve banked silver.")
                } else {
                    self.heading = (self.heading + 2) % 4;
                    self.fatigue = (self.fatigue + 1).min(4);
                    text("You hear your own last breath. +1 fatigue. You turn away.")
                }
            }
            ("Return", "recall") => {
                let cost = self.silver / 4;
                self.silver -= cost;
                let msg = self.ascend();
                format!("Paid {cost} silver. {msg}")
            }
            _ => text("That choice is unavailable."),
        }
    }
    fn ignite(&mut self) {
        self.floors[self.depth].lit = true;
        self.warm();
        self.heat = 100;
        self.fatigue = (self.fatigue - 1).max(0);
        self.menu.clear()
    }
    fn action(&mut self, cmd: &str) -> String {
        if self.foe.is_some() {
            return self.fight(cmd);
        }
        if !self.menu.is_empty() {
            return self.service(cmd);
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
            _ if cmd.starts_with("visit ") && cmd.len() == 7 => {
                self.quick_trip(cmd.as_bytes()[6] as char)
            }
            "talent" if self.power_cost() && self.depth > 0 => {
                let report = self.power();
                if self.wizard {
                    for y in -3..=3 {
                        for x in -3..=3 {
                            let q = [self.pos[0] + x, self.pos[1] + y];
                            if at(self.map(), q) != '#'
                                && !self.floors[self.depth].seen.contains(&q)
                            {
                                self.floors[self.depth].seen.push(q);
                            }
                        }
                    }
                    self.journey.lost = false;
                    self.journey.omen = true;
                    if self.training[2] >= 3 {
                        self.journey.guard = true;
                    }
                    format!("Lantern Light marks nearby rooms and thy next foe. {report}")
                } else {
                    self.journey.guard = true;
                    self.heat = (self.heat + 20).min(100);
                    if self.training[2] >= 3 {
                        self.journey.omen = true;
                    }
                    format!("Brace for the next cold check or attack. {report}")
                }
            }
            "recall" if self.depth > 0 => self.open("Return"),
            "heal" if self.bandages > 0 && self.health != Damage::default() => {
                self.bandages -= 1;
                self.health.recover();
                text("You bind the worst injury.")
            }
            "heal" => text("No injury to bind or out of bandages."),
            _ => self.hint(),
        }
    }
    fn apply(&mut self, cmd: &str) -> String {
        self.journey.last_action = cmd.into();
        let mut msg = self.action(cmd);
        self.journey.revision += 1;
        if self.health.dying {
            msg = self.rescue()
        }
        self.discover();
        if !matches!(cmd, "left" | "right" | "forward" | "back" | "close") || self.foe.is_some() {
            self.log.push(msg.clone())
        }
        if self.log.len() > 12 {
            self.log.drain(..self.log.len() - 12);
        }
        self.journey.last_result = msg.clone();
        msg
    }
    fn view(&self, msg: String) -> Value {
        let mut obj = serde_json::to_value(self).unwrap();
        let o = obj.as_object_mut().unwrap();
        o.remove("floors");
        o.remove("rng");
        o.insert("sheet".into(), self.sheet());
        o.insert("extra".into(), self.extra_view());
        let d = self.depth;
        if d > 0 {
            o.insert("warden_kind".into(), json!(Foe::new(d as i32, true).kind));
        }
        for (k,v) in json!({"map":self.map(),"floor":self.floors[d],"title":TITLES[d],"tile":self.tile(),"x":self.pos[0],"y":self.pos[1],"phase":if self.foe.is_some(){"Duel"}else{"Walk"},"condition":self.health.label(),"attack":self.attack(),"defense":self.defence(),"tough":self.tough(),"power":self.power_cost(),"chill":self.chill(),"msg":msg}).as_object().unwrap(){o.insert(k.clone(),v.clone());}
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
                // Previously solid edges now open onto the new galleries.
                floor.seen.retain(|p| p[0] >= 0 && p[1] >= 0);
            }
        }
        if g.version == 2 {
            g.version = 3;
            g.hero = Hero::start(g.wizard);
            if g.bells >= g.level as usize {
                g.hero.hunts = g.hunt_goal()
            }
        }
        g.valid().then_some(g)
    }
    fn load_with_backup(&self) -> Option<Game> {
        let hero = self.read()?;
        let bytes = fs::read(&self.0).ok()?;
        let old = serde_json::from_slice::<Value>(&bytes).ok()?["version"].as_u64()?;
        if old < 3 {
            let archive = self.0.with_extension(if old == 1 {
                "before-1.0.json"
            } else {
                "before-1.1.json"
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
    let root = PathBuf::from(std::env::args_os().nth(1).expect("save directory"));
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
                        "{}    /    Lv {}    /    {} bells",
                        g.name, g.level, g.bells
                    ),
                    None if slot(i).0.exists() => text("Unreadable save"),
                    None => String::new(),
                })
                .collect();
            json!({"slots":list})
        } else if verb == "preview" {
            let wizard = parts.next() == Some("wizard");
            if let Some(hero) = Hero::draft(wizard, parts.next().unwrap_or("")) {
                let mut g = Game::new(String::new(), wizard, 0, 1);
                g.hero = hero;
                json!({"sheet":g.sheet(),"attack":g.attack(),"defense":g.defence(),"tough":g.tough()})
            } else {
                json!({"error":"Invalid draft"})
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
                    let wizard = parts.next() == Some("wizard");
                    let look = parts
                        .next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0)
                        .min(4);
                    let hero = if verb == "forge" {
                        Hero::custom(wizard, parts.next().unwrap_or(""))
                    } else {
                        Some(Hero::start(wizard))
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
                        let mut g = Game::new(
                            if name.is_empty() { text("Ash") } else { name },
                            wizard,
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
                        _ => text("Old command ignored. Thy position is current."),
                    }
                } else {
                    g.apply(cmd)
                })
            }
            if let Some((save, g)) = &active {
                let prompt = msg.unwrap_or_else(|| {
                    if !g.menu.is_empty() && !g.journey.last_result.is_empty() {
                        return g.journey.last_result.clone();
                    }
                    if g.foe.is_some() {
                        text("The fight resumes.")
                    } else {
                        g.hint()
                    }
                });
                let mut view = g.view(prompt);
                if let Err(e) = save.write(g) {
                    view["msg"] = json!(format!("SAVE FAILED: {e}"));
                    view["save_failed"] = json!(true)
                }
                view
            } else {
                json!({"error":"Could not read this character."})
            }
        };
        writeln!(out, "{answer}")?;
        out.flush()?;
    }
    Ok(())
}
#[cfg(test)]
mod tests;
