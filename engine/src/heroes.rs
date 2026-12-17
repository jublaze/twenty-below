use super::*;

// Human creation and the silver economy. Money never uses floating point.
pub const RELICS: [(&str, &str); 20] = [
    (
        "Saint’s brass compass",
        "Its needle points to the bell. Even through stone.",
    ),
    (
        "Widow’s ice cleats",
        "Someone etched two sets of initials in the iron.",
    ),
    (
        "The choir’s little eye",
        "It blinks whenever thou singest off key.",
    ),
    (
        "Bellfounder’s clasp",
        "The clasp is still hot. The forge died ages ago.",
    ),
    (
        "The moon’s lost penny",
        "On one side, a king. On the other, his debts.",
    ),
    (
        "Thread of summer",
        "Sunlight leaks from the end of the spool.",
    ),
    (
        "The tooth of the mill",
        "It still bites. Handle by the blunt end.",
    ),
    ("Glass slippers", "Each step sounds like a tiny toast."),
    (
        "A sailor’s wedding band",
        "Hold it to thy ear. Hear the tide come in.",
    ),
    ("The hollow heart", "Thy pulse now has an echo."),
    (
        "Stag of the first snow",
        "A crown of antlers grows across the metal.",
    ),
    (
        "The baker’s banner",
        "It smells of hot bread and very bad ideas.",
    ),
    ("A lightning rod", "Thunder follows, three rooms late."),
    ("Two left feet", "They fit. Best ask no questions."),
    (
        "A ring of keys",
        "Only one key. Only one door left to find.",
    ),
    (
        "The queen’s last scale",
        "A tiny dragon sleeps inside the silver.",
    ),
    (
        "The butcher’s plate",
        "Its edge has turned a hundred blades.",
    ),
    ("The moth king’s shroud", "Somehow, there is no hole in it."),
    ("A shard of dawn", "Thy shadow jumps back a pace."),
    ("Boots of the last watch", "They remember every step home."),
];
pub const FEATS: [&str; 5] = [
    "Dodge Focus",
    "Wealthy",
    "Great Fortitude",
    "Iron Will",
    "Lightning Reflexes",
];
pub const KEYS: [&str; 6] = ["weapon", "boots", "ring", "armor", "shield", "cloak"];
const KIT: [[&str; 5]; 7] = [
    [
        "Short sword",
        "Arming sword",
        "Falchion",
        "Sun steel",
        "Sword of the watch",
    ],
    [
        "Bare feet",
        "Trail boots",
        "Grip soles",
        "Wyrmhide boots",
        "Seven-league boots",
    ],
    [
        "No ring",
        "Tin signet",
        "Moonstone ring",
        "Eye of glass",
        "Band of the North",
    ],
    ["Clothes", "Leather", "Mail", "Brigandine", "Star plate"],
    [
        "No shield",
        "Buckler",
        "Kite shield",
        "Tower shield",
        "Winter gate",
    ],
    [
        "No cloak",
        "Wool cloak",
        "Fur mantle",
        "Court mantle",
        "Royal ermine",
    ],
    [
        "Ash staff",
        "Yew staff",
        "Copper crook",
        "Staff of sparks",
        "Starfall staff",
    ],
];
const WIZARD: [[&str; 5]; 2] = [
    [
        "Clothes",
        "Padded robe",
        "Silk ward",
        "Frostweave",
        "Dragon silk",
    ],
    [
        "No ward",
        "Rune disc",
        "Mirror disc",
        "Astral seal",
        "Moon aegis",
    ],
];
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hero {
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
}
impl Hero {
    pub fn start(wizard: bool) -> Self {
        Self {
            ability: if wizard {
                [0, 1, 1, 2, 2, 0]
            } else {
                [2, 2, 1, 0, 1, 0]
            },
            ..Default::default()
        }
    }
    pub fn valid(&self) -> bool {
        self.valid_draft() && self.ability.iter().sum::<i32>() == 6
    }
    fn valid_draft(&self) -> bool {
        (0..10000).contains(&self.pennies)
            && (0..=12).contains(&self.danger)
            && self.feat < FEATS.len()
            && self.bonus_skill < 3
            && self.ability.iter().all(|x| (0..=5).contains(x))
            && self.ability.iter().sum::<i32>() <= 6
            && [self.boots, self.ring, self.shield]
                .iter()
                .all(|n| (0..=4).contains(n))
    }
    pub fn custom(wizard: bool, choice: &str) -> Option<Self> {
        Self::draft(wizard, choice).filter(Self::valid)
    }
    pub fn draft(wizard: bool, choice: &str) -> Option<Self> {
        let v = choice
            .split(',')
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if v.len() != 8 {
            return None;
        }
        let mut hero = Self::start(wizard);
        hero.ability.copy_from_slice(&v[..6]);
        hero.feat = v[6] as usize;
        hero.bonus_skill = v[7] as usize;
        hero.valid_draft().then_some(hero)
    }
}
impl Game {
    pub fn scores(&self) -> [i32; 6] {
        let mut a = self.hero.ability;
        for i in 0..self.level / 6 {
            a[if self.wizard { [3, 4, 2] } else { [0, 2, 1] }[i as usize]] += 1
        }
        a[5] += (self.cloak - 2).max(0);
        a
    }
    pub fn wealth_score(&self) -> i32 {
        5 + self.scores()[5] + 4 * i32::from(self.hero.feat == 1) + (self.wealth - 1)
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
        if self.wizard {
            self.level / 2
        } else {
            self.level
        }
    }
    pub fn fort(&self) -> i32 {
        self.scores()[2]
            + if self.wizard {
                self.level / 3
            } else {
                2 + self.level / 2
            }
            + 2 * i32::from(self.hero.feat == 2)
            + self.training[1] / 2
    }
    pub fn reflex(&self) -> i32 {
        self.scores()[1] + self.level / 3 + 2 * i32::from(self.hero.feat == 4) + self.hero.boots
    }
    pub fn will(&self) -> i32 {
        self.scores()[4]
            + if self.wizard {
                2 + self.level / 2
            } else {
                self.level / 3
            }
            + 2 * i32::from(self.hero.feat == 3)
            + (self.training[2] + 1) / 2
            + self.hero.ring
    }
    pub fn max_conviction(&self) -> i32 {
        3 + (self.level - 1) / 2
    }
    pub fn skill(&self, i: usize) -> i32 {
        let a = self.scores();
        let ranks = if self.hero.bonus_skill == i {
            self.level + 3
        } else {
            0
        };
        ranks + a[[4, 3, 4][i]]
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
        if self.wizard && (3..=4).contains(&i) {
            WIZARD[i - 3][t]
        } else {
            KIT[if i == 0 && self.wizard { 6 } else { i }][t]
        }
    }
    pub fn price(&self, i: usize) -> i32 {
        [12, 7, 11, 14, 10, 9][i] * [1, 3, 7, 15, 0][self.tier(i) as usize]
            + (self.bells as i32 / 4) * 2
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
            return text("You need more silver. Check the bank.");
        }
        self.silver -= price;
        format!("Equipped {} for {price} silver.", self.upgrade(i))
    }
    pub fn sheet(&self) -> Value {
        let a = self.scores();
        let gear:Vec<_>=(0..6).map(|i|{let t=self.tier(i) as usize;json!({"id":KEYS[i],"tier":t,"name":self.item(i,t),"next":self.item(i,(t+1).min(4)),"price":self.price(i)})}).collect();
        let roles = if self.wizard {
            [
                "Fire Shaping",
                "Lantern Light",
                "Wardcraft",
                "Staff training",
            ]
        } else {
            ["Weapon Training", "Tough", "Drive", "Brace"]
        };
        let mut skills: Vec<(&str, usize)> = if self.wizard {
            vec![
                ("Concentration", 2),
                ("Arcana", 3),
                ("Medicine", 4),
                ("Notice", 4),
            ]
        } else {
            vec![("Climb", 0), ("Jump", 0), ("Intimidate", 5), ("Notice", 4)]
        };
        skills.push([("Survival", 4), ("Search", 3), ("Sense Motive", 4)][self.hero.bonus_skill]);
        skills.extend(
            [
                ("Craft", 3),
                ("Diplomacy", 5),
                ("Ride", 1),
                ("Swim", 0),
                ("Stealth", 1),
                ("Bluff", 5),
            ]
            .into_iter()
            .take(a[3] as usize),
        );
        let known: Vec<_> = skills
            .iter()
            .map(|(s, i)| json!([s, self.level + 3, a[*i] + self.level + 3]))
            .collect();
        json!({"abilities":a,"feat":FEATS[self.hero.feat],"role_feats":roles,"skills":known,
  "base":self.combat_base(),"fort":self.fort(),"reflex":self.reflex(),"will":self.will(),
  "reputation":if self.wizard{1+self.level/4}else{(self.level+1)/4},"wealth":self.wealth_score(),"rate":self.rate(),
  "interest_next":(self.bank as i64*self.rate()+self.hero.pennies)/10000,
  "gear":gear,"conviction":self.max_conviction(),"express":self.express(),"need":self.hunt_goal()})
    }
    pub fn express(&self) -> bool {
        self.depth == 1 || (self.depth > 0 && self.depth % 5 == 0 && self.tile() == 'L')
    }
    pub fn ascend(&mut self) -> String {
        let dest = if self.express() { 0 } else { self.depth - 1 };
        self.clock(10);
        self.arrive(dest);
        if dest == 0 {
            return text("Morning air! North to the square, then north to the shrine.");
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
    pub fn patrol(&mut self, wait: bool) -> Option<String> {
        if self.depth == 0
            || (!matches!(self.tile(), '.' | 'J' | 'O' | 'C' | 'K')
                && !(wait && self.tile() == 'S'))
        {
            return None;
        }
        let d = self.depth as i32;
        self.hero.danger += if wait { 3 } else { 1 };
        let threat = self.hero.danger;
        if threat < 4 || (threat < 13 && self.roll() > 1 + (threat - 3) / 2 + d / 8) {
            return None;
        }
        self.hero.danger = 0;
        self.hero.patrols += 1;
        let level = (d - 1 + (self.roll() / 8) - i32::from(d > 3)).clamp(1, 19);
        let species = rules::roster(level, d);
        let roll = (self.roll() - 1) * 20 + self.roll() - 1;
        let kind = species[roll as usize % species.len()];
        if self.hero.bonus_skill == 2 && self.roll() + self.skill(2) >= 12 + d / 2 {
            self.journey.omen = true;
        }
        self.foe = Some(Foe::spawn(kind, level, false));
        Some(text("Boots on stone. Something has found thee!"))
    }
    pub fn treasure(&mut self) -> String {
        let d = self.depth;
        if self.hero.finds[d] {
            return text("Only dust remains. Expensive dust.");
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
                "Cold and chill cleared."
            }
            2 => {
                self.journey.omen = true;
                "The next foe is exposed."
            }
            3 => {
                self.health.recover();
                self.bandages += 1;
                "One injury healed. +1 bandage."
            }
            4 => {
                self.journey.guard = true;
                "Thy next defense is blessed."
            }
            _ => {
                self.fatigue = 0;
                "Fatigue cleared."
            }
        };
        self.hero.relics.push(relic.into());
        let result = if self.tier(n) < (1 + (d as i32 - 1) / 5) {
            format!("Equipped {}.", self.upgrade(n))
        } else {
            self.silver += 12 + d as i32;
            self.conviction += 1;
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
        "0,0,0,0,0,0,5,0",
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
