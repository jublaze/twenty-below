use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Damage {
    pub hurt: i32,
    pub wounds: i32,
    pub disabled: bool,
    pub dying: bool,
}
impl Damage {
    pub fn label(&self) -> String {
        if self.dying {
            "Dying".into()
        } else if self.disabled {
            "Disabled".into()
        } else if self.wounds > 0 {
            format!("Wounded {} / Hurt {}", self.wounds, self.hurt)
        } else if self.hurt > 0 {
            format!("Hurt {}", self.hurt)
        } else {
            "Sound".into()
        }
    }
    pub fn penalty(&self) -> i32 {
        if self.disabled {
            4
        } else if self.wounds > 0 {
            2
        } else {
            0
        }
    }
    pub fn save(&mut self, roll: i32, bonus: i32, damage: i32) -> String {
        let dc = 15 + damage;
        let modifier = bonus - self.hurt - self.wounds;
        let mut miss = dc - roll - modifier;
        // Even an impossible Toughness check caps the result on a natural 20.
        if roll == 20 {
            miss = miss.min(9)
        }
        if miss >= 15 || (miss >= 10 && self.disabled) {
            self.dying = true;
        } else if miss >= 10 {
            self.disabled = true;
        } else if miss >= 5 {
            self.wounds += 1
        } else if miss > 0 {
            self.hurt += 1
        }
        format!(
            "Toughness {roll}{modifier:+} vs {dc}   {}",
            if miss <= 0 {
                "saved".to_owned()
            } else {
                self.label()
            }
        )
    }
    pub fn recover(&mut self) {
        if self.disabled {
            self.disabled = false;
            self.wounds = 1
        } else if self.wounds > 0 {
            self.wounds -= 1
        } else {
            self.hurt = (self.hurt - 2).max(0)
        }
    }
}
pub fn hits(face: i32, attack: i32, defense: i32) -> bool {
    face == 20 || (face != 1 && face + attack >= defense)
}
// Source and adaptation details in docs/rules.md. The first column is the
// starting creature level, followed by base combat at that level. Add Warrior
// levels to an intelligent creature. Templates keep the host progression.
const SPECIES: [(&str, i32, i32, i32, i32, i32, i32); 19] = [
    // name, base level, base combat, Dex + size, dodge, hide, weapon
    ("Kobold", 1, 1, 2, 1, 1, 2),
    ("Goblin", 1, 1, 1, 0, 1, 2),
    ("Orc", 1, 1, 0, 0, 2, 3),
    ("Dwarf", 1, 1, 0, 0, 3, 2),
    ("Harpy", 7, 7, 2, 0, 1, 2),
    ("Cave troll", 6, 4, -1, 0, 5, 6),
    ("Bugbear", 3, 2, 1, 0, 3, 4),
    ("Double", 1, 1, 1, 0, 2, 3),
    ("Ghoul", 2, 1, 2, 0, 2, 3),
    ("Minotaur", 6, 6, -1, 0, 4, 6),
    ("Ogre", 5, 3, -1, 0, 4, 6),
    ("Frost giant", 14, 10, -2, 0, 7, 8),
    ("Vampire", 1, 1, 2, 0, 3, 4),
    ("Cinder fiend", 8, 8, 2, 0, 4, 5),
    ("Ice dragon", 15, 15, -1, 0, 7, 7),
    ("Crypt rat", 1, 0, 4, 0, 0, 1),
    ("Rime wolf", 2, 1, 2, 0, 2, 3),
    ("Bell skeleton", 1, 0, 1, 0, 2, 2),
    ("Glass spider", 1, 0, 4, 0, 1, 1),
];
pub fn roster(level: i32, depth: i32) -> Vec<usize> {
    (0..SPECIES.len())
        .filter(|&i| {
            SPECIES[i].1 <= level
                && match i {
                    7 => depth >= 4,
                    12 => depth >= 8,
                    _ => true,
                }
        })
        .collect()
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Foe {
    pub kind: usize,
    pub level: i32,
    pub name: String,
    pub defense: i32,
    pub attack: i32,
    pub toughness: i32,
    pub damage: i32,
    pub track: Damage,
    pub keeper: bool,
    #[serde(default)]
    pub rounds: u32,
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
        let kind = if SPECIES[kind].1 > level { 1 } else { kind };
        Self::spawn(kind, level, keeper)
    }
    pub fn spawn(kind: usize, level: i32, keeper: bool) -> Self {
        let (name, base, bcb, agility, dodge, hide, weapon) = SPECIES[kind];
        let combat = match kind {
            17 => level / 2,
            15 | 16 | 18 => 3 * level / 4,
            _ => bcb + level - base,
        };
        let rank = level - 1;
        Self {
            kind,
            level,
            name: if level == 20 {
                "The Last Kobold".into()
            } else {
                format!("{} {}", if keeper { "Warden" } else { "Lost" }, name)
            },
            defense: 10 + agility + combat + dodge,
            attack: agility + combat,
            toughness: hide + rank / 3,
            damage: weapon + rank / 3,
            track: Damage::default(),
            keeper,
            rounds: 0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiple_wounds() {
        let mut t = Damage::default();
        t.save(10, 0, 0);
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
            (16, "Sound"),
            (15, "Hurt"),
            (11, "Wounded"),
            (6, "Disabled"),
            (1, "Dying"),
        ] {
            let mut t = Damage::default();
            t.save(roll, 0, 1);
            assert!(t.label().starts_with(state));
        }
    }
}
