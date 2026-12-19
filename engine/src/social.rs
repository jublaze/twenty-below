use crate::paths::{SkillId, Vice, Virtue};
use crate::powers::PowerId;
use crate::rules::Attitude;
use serde::{Deserialize, Serialize};

/// Named Hearthcross residents with persistent True20 Attitudes & social hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResidentId {
    Hugh,    // Innkeeper (The Lantern Inn, tile 'I')
    Elin,    // Bell-keeper (Shrine of the Thaw, tile 'H')
    Garrick, // Smith (Kindling & Co., tile 'P')
    Hal,     // Town Crier (Market Square, tile 'M')
    Maren,   // Vault Keeper (The Counting Vault, tile 'A')
    Bram,    // Watch Captain (Watchpost, tile 'G')
    Vex,     // Back-alley Fence (Guild Alley, tile 'Y')
    Pip,     // Rescued Bell-ringer / Bell-Ringer's Row (tile 'N')
}

pub const ALL_RESIDENTS: [ResidentId; 8] = [
    ResidentId::Hugh,
    ResidentId::Elin,
    ResidentId::Garrick,
    ResidentId::Hal,
    ResidentId::Maren,
    ResidentId::Bram,
    ResidentId::Vex,
    ResidentId::Pip,
];

impl ResidentId {
    pub fn id(self) -> &'static str {
        match self {
            ResidentId::Hugh => "hugh",
            ResidentId::Elin => "elin",
            ResidentId::Garrick => "garrick",
            ResidentId::Hal => "hal",
            ResidentId::Maren => "maren",
            ResidentId::Bram => "bram",
            ResidentId::Vex => "vex",
            ResidentId::Pip => "pip",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ResidentId::Hugh => "Hugh",
            ResidentId::Elin => "Elin",
            ResidentId::Garrick => "Garrick",
            ResidentId::Hal => "Hal",
            ResidentId::Maren => "Maren",
            ResidentId::Bram => "Captain Bram",
            ResidentId::Vex => "Vex",
            ResidentId::Pip => "Widow Martha & Pip",
        }
    }

    pub fn role_title(self) -> &'static str {
        match self {
            ResidentId::Hugh => "Innkeeper",
            ResidentId::Elin => "Bell Keeper",
            ResidentId::Garrick => "Master Smith",
            ResidentId::Hal => "Town Crier",
            ResidentId::Maren => "Vault Keeper",
            ResidentId::Bram => "Watch Captain",
            ResidentId::Vex => "Alley Fence",
            ResidentId::Pip => "Bell-Ringer's Row",
        }
    }

    pub fn tile(self) -> char {
        match self {
            ResidentId::Hugh => 'I',
            ResidentId::Elin => 'H',
            ResidentId::Garrick => 'P',
            ResidentId::Hal => 'M',
            ResidentId::Maren => 'A',
            ResidentId::Bram => 'G',
            ResidentId::Vex => 'Y',
            ResidentId::Pip => 'N',
        }
    }

    pub fn default_attitude(self) -> Attitude {
        match self {
            ResidentId::Hugh | ResidentId::Elin | ResidentId::Hal => Attitude::Friendly,
            ResidentId::Garrick | ResidentId::Maren | ResidentId::Pip => Attitude::Indifferent,
            ResidentId::Bram | ResidentId::Vex => Attitude::Unfriendly,
        }
    }

    pub fn from_tile(tile: char) -> Option<Self> {
        ALL_RESIDENTS.into_iter().find(|r| r.tile() == tile)
    }

    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        ALL_RESIDENTS
            .into_iter()
            .find(|r| r.id().eq_ignore_ascii_case(s) || r.name().eq_ignore_ascii_case(s))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ResidentState {
    pub id: ResidentId,
    pub attitude: Attitude,
    pub met: bool,
    pub talked_today: bool,
    pub discount: bool,
}

impl Default for ResidentState {
    fn default() -> Self {
        Self {
            id: ResidentId::Hugh,
            attitude: Attitude::Friendly,
            met: false,
            talked_today: false,
            discount: false,
        }
    }
}

pub fn default_residents() -> Vec<ResidentState> {
    ALL_RESIDENTS
        .into_iter()
        .map(|id| ResidentState {
            id,
            attitude: id.default_attitude(),
            met: id == ResidentId::Hugh,
            talked_today: false,
            discount: false,
        })
        .collect()
}

/// Interactive multi-approach social/exploration scene (works in BOTH Hearthcross & the 20 Floors!).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneChoice {
    pub id: String,
    pub label: String,
    pub skill: Option<SkillId>,
    pub power: Option<PowerId>,
    pub dc: i32,
    pub virtue: Option<Virtue>,
    pub vice: Option<Vice>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveScene {
    pub id: String,
    pub title: String,
    pub speaker: String,
    pub portrait: String,
    pub location: String, // "town" or "dungeon"
    pub attitude: Attitude,
    pub prompt: String,
    pub choices: Vec<SceneChoice>,
    pub floor: usize,
    pub hostile_kind: Option<usize>,
    pub hostile_count: usize,
}

/// Build an authentic Hearthcross "Social Dungeon" encounter for a district tile.
pub fn town_scene_for_tile(
    tile: char,
    hour: u64,
    bells: usize,
    stronghouse_raided: bool,
    town_threat: i32,
) -> Option<ActiveScene> {
    let night = !(6..20).contains(&hour);
    match tile {
        'M' => Some(ActiveScene {
            id: "town_coin_clipper".into(),
            title: "Ye Clipped Silver".into(),
            speaker: "Sly Peddler".into(),
            portrait: "crier".into(),
            location: "town".into(),
            attitude: Attitude::Indifferent,
            prompt: "A hooded peddler sells fake charms in Market Square. Forsooth, his coin scale cheats.".into(),
            choices: vec![
                SceneChoice {
                    id: "expose".into(),
                    label: "Sense Motive • Spot the scam".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Catch his rigged scale. (+1 Rep, -1 Threat)".into(),
                },
                SceneChoice {
                    id: "truth".into(),
                    label: "Truth-Reading • Make him confess".into(),
                    skill: None,
                    power: Some(PowerId::TruthReading),
                    dc: 12,
                    virtue: Some(Virtue::Humility),
                    vice: None,
                    detail: "Reveal the lie with power, no fight. (-1 Threat)".into(),
                },
                SceneChoice {
                    id: "market_perform".into(),
                    label: "Perform • Sing to the crowd".into(),
                    skill: Some(SkillId::Perform),
                    power: None,
                    dc: 12,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Steal his crowd with song. (+12s, +1 Rep, -1 Threat)".into(),
                },
                SceneChoice {
                    id: "shakedown".into(),
                    label: "Intimidate • Take his silver".into(),
                    skill: Some(SkillId::Intimidate),
                    power: None,
                    dc: 13,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Take a cut to stay quiet. (+14s, -1 Rep, Greed)".into(),
                },
                SceneChoice {
                    id: "gossip".into(),
                    label: "Gather Info • Ask Hal for news".into(),
                    skill: Some(SkillId::GatherInfo),
                    power: None,
                    dc: 12,
                    virtue: None,
                    vice: None,
                    detail: "Hear tips on the next Warden and traps.".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(19),
            hostile_count: 1,
        }),
        'W' => Some(ActiveScene {
            id: "town_frozen_watchman".into(),
            title: "Frost on the Canal".into(),
            speaker: "Watchman Toren".into(),
            portrait: "pip".into(),
            location: "town".into(),
            attitude: Attitude::Unfriendly,
            prompt: "A freezing watchman shivers under the canal bridge. Alas, his lantern fell over.".into(),
            choices: vec![
                SceneChoice {
                    id: "treat".into(),
                    label: "Medicine • Wrap his frozen hands".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Warm and bandage him. (+1 Rep, -1 Threat, Bram likes thee more)".into(),
                },
                SceneChoice {
                    id: "cure".into(),
                    label: "Cure • Heal him".into(),
                    skill: None,
                    power: Some(PowerId::Cure),
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Heal him with power. (+1 Rep, -1 Threat, +10s)".into(),
                },
                SceneChoice {
                    id: "warm".into(),
                    label: "Fire Shaping • Light his fire-pot".into(),
                    skill: None,
                    power: Some(PowerId::FireShaping),
                    dc: 11,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Blast the ice with fire. (+1 Rep, -1 Threat, Charity)".into(),
                },
                SceneChoice {
                    id: "loot".into(),
                    label: "Sleight of Hand • Steal his badge".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Swipe his silver badge. (+16s, Greed — fight if caught!)".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(21),
            hostile_count: 1,
        }),
        'G' => Some(ActiveScene {
            id: "town_watchpost".into(),
            title: "The Watch Gate".into(),
            speaker: "Captain Bram".into(),
            portrait: "bram".into(),
            location: "town".into(),
            attitude: Attitude::Unfriendly,
            prompt: format!(
                "Captain Bram taps the bell. '{} bells back, Town Threat {}. Speak thy piece.'",
                bells, town_threat
            ),
            choices: vec![
                SceneChoice {
                    id: "diplomacy".into(),
                    label: "Diplomacy • Share Watch news".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Bram warms to thee. (-1 Threat, +12s)".into(),
                },
                SceneChoice {
                    id: "bluff".into(),
                    label: "Bluff • Fake a Shrine pass".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "Bluff thy way to Watch secrets. (+8s, Stronghouse tip)".into(),
                },
                SceneChoice {
                    id: "patrol_bounty".into(),
                    label: "Fight • Clear the alley thugs".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Fight 2 Street Footpads outside! (-2 Threat, +25s)".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(20),
            hostile_count: 2,
        }),
        'Y' => Some(ActiveScene {
            id: if night { "town_alley_muggers" } else { "town_guild_alley" }.into(),
            title: if night { "Knives in Guild Alley" } else { "Vex’s Alley Stall" }.into(),
            speaker: if night { "Alley Cutpurse" } else { "Vex the Fence" }.into(),
            portrait: "vex".into(),
            location: "town".into(),
            attitude: if night { Attitude::Hostile } else { Attitude::Unfriendly },
            prompt: if night {
                "Two shadowy rogues step out with knives. 'Half thy purse, or we poke thee.'"
            } else {
                "Vex twirls a brass lockpick in the shadows. 'Seeking shortcuts, or quiet coin?'"
            }.into(),
            choices: if night {
                vec![
                    SceneChoice {
                        id: "fight_muggers".into(),
                        label: "Fight • Draw thy steel!".into(),
                        skill: None,
                        power: None,
                        dc: 0,
                        virtue: None,
                        vice: Some(Vice::Wrath),
                        detail: "Fight 2 Alley Cutpurses. (-2 Threat if thou winnest)".into(),
                    },
                    SceneChoice {
                        id: "intimidate_muggers".into(),
                        label: "Intimidate • Stare them down".into(),
                        skill: Some(SkillId::Intimidate),
                        power: None,
                        dc: 14,
                        virtue: None,
                        vice: None,
                        detail: "Scare them off! (-1 Threat, +1 Rep, +6s)".into(),
                    },
                    SceneChoice {
                        id: "bluff_muggers".into(),
                        label: "Bluff • 'Bram is right behind thee!'".into(),
                        skill: Some(SkillId::Bluff),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Send them running, no fight. (-1 Threat)".into(),
                    },
                    SceneChoice {
                        id: "stealth_muggers".into(),
                        label: "Acrobatics / Stealth • Slip away".into(),
                        skill: Some(SkillId::Acrobatics),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Leap the barrels and vanish. Safe!".into(),
                    },
                ]
            } else {
                vec![
                    SceneChoice {
                        id: "fence_deal".into(),
                        label: "Diplomacy • Swap rumors".into(),
                        skill: Some(SkillId::Diplomacy),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Win Vex over: +1 Smoke Bomb, +1 Bandage, Stronghouse tip.".into(),
                    },
                    SceneChoice {
                        id: "fence_mind".into(),
                        label: "Mind Touch • Peek at his stash".into(),
                        skill: None,
                        power: Some(PowerId::MindTouch),
                        dc: 13,
                        virtue: None,
                        vice: Some(Vice::Envy),
                        detail: "Read his stash spot from his mind. (+15s)".into(),
                    },
                    SceneChoice {
                        id: "fence_raid".into(),
                        label: "Intimidate • Rob his stash".into(),
                        skill: Some(SkillId::Intimidate),
                        power: None,
                        dc: 16,
                        virtue: None,
                        vice: Some(Vice::Greed),
                        detail: "Take his coin (+22s) — or fight his guards!".into(),
                    },
                ]
            },
            floor: 0,
            hostile_kind: Some(19),
            hostile_count: 2,
        }),
        'V' if !stronghouse_raided => Some(ActiveScene {
            id: "town_stronghouse".into(),
            title: "The Stronghouse".into(),
            speaker: "Iron Vault Door".into(),
            portrait: "bank".into(),
            location: "town".into(),
            attitude: Attitude::Hostile,
            prompt: "A greedy collector locks up stolen family bells here. A Night Watchman guards the door.".into(),
            choices: vec![
                SceneChoice {
                    id: "heist_stealth".into(),
                    label: "Disable Device • Pick the vault".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 15,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Loot unseen: +40s, +2 Bandages, +1 Thieves' Picks. Fight if caught!".into(),
                },
                SceneChoice {
                    id: "heist_return".into(),
                    label: "Search • Return the family bells".into(),
                    skill: Some(SkillId::Search),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Give bells back to Bell-Ringer's Row! (-2 Threat, +2 Rep, +15s, opens shortcut)".into(),
                },
                SceneChoice {
                    id: "heist_force".into(),
                    label: "Fight • Kick down the door!".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Wrath),
                    detail: "Battle the Night Watchman for +45s!".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(21),
            hostile_count: 1,
        }),
        'N' => Some(ActiveScene {
            id: "town_bell_row".into(),
            title: "Bell-Ringer’s Row".into(),
            speaker: "Widow Martha".into(),
            portrait: "martha".into(),
            location: "town".into(),
            attitude: Attitude::Indifferent,
            prompt: "Frozen bells hang over every door. Widow Martha watches thee, holding a cracked tuning fork.".into(),
            choices: vec![
                SceneChoice {
                    id: "comfort".into(),
                    label: "Diplomacy • Comfort her".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Share kind words. (+1 Rep, Kindness, +1 Conviction)".into(),
                },
                SceneChoice {
                    id: "craft_bell".into(),
                    label: "Craft • Mend her tuning fork".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Fix her fork for food, Warming Draught & +10s.".into(),
                },
                SceneChoice {
                    id: "arcana_bell".into(),
                    label: "Arcana • Tune the handbells".into(),
                    skill: Some(SkillId::Arcana),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: None,
                    detail: "Hark! Hear the next floor's chime. (+2 Insight vs next Warden)".into(),
                },
                SceneChoice {
                    id: "martha_heart".into(),
                    label: "Heart Shaping • Warm her heart".into(),
                    skill: None,
                    power: Some(PowerId::HeartShaping),
                    dc: 11,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Soothe her sorrow with power. (+2 Rep, +1 Conviction, Warming Draught)".into(),
                },
            ],
            floor: 0,
            hostile_kind: None,
            hostile_count: 0,
        }),
        _ => None,
    }
}

/// Recurring Dungeon Characters (Floors 3, 6, 8, 12, 14) with persistent cross-floor memory!
pub fn recurring_dungeon_scene(floor: usize, kestrel_stage: u8, kestrel_ally: bool) -> Option<ActiveScene> {
    match floor {
        3 if kestrel_stage == 0 => Some(ActiveScene {
            id: "recurring_kestrel_1".into(),
            title: "Kestrel the Rival (Act I)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: Attitude::Unfriendly,
            prompt: "A sly rogue tosses a stolen bell-clapper. 'Beat thee to Floor 3! Team up, or race?'".into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel_partner".into(),
                    label: "Diplomacy • Offer a fair split".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Temperance),
                    vice: None,
                    detail: "Make an ally! (+12s, Bell marked, helps thee on Floors 8 & 14)".into(),
                },
                SceneChoice {
                    id: "kestrel_outwit".into(),
                    label: "Bluff • Trick her with a fake vault".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "Take her stash (+20s, Alchemist's Fire). She becomes thy rival!".into(),
                },
                SceneChoice {
                    id: "kestrel_pick".into(),
                    label: "Sleight of Hand • Swipe her Smoke Bomb".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Pocket +1 Smoke Bomb & +16s. Fight if caught!".into(),
                },
            ],
            floor: 3,
            hostile_kind: Some(19),
            hostile_count: 1,
        }),
        6 => Some(ActiveScene {
            id: "recurring_watch_patrol_6".into(),
            title: "Trapped Watchmen".into(),
            speaker: "Sergeant Aldric".into(),
            portrait: "bram".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "Two Watchmen sit trapped behind an icy grate. 'Prithee, delver—free us before our boots freeze!'".into(),
            choices: vec![
                SceneChoice {
                    id: "patrol_climb".into(),
                    label: "Climb • Reach the high latch".into(),
                    skill: Some(SkillId::Climb),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Free them! (-2 Threat, +2 Rep, Bram warms up, +20s)".into(),
                },
                SceneChoice {
                    id: "patrol_disable".into(),
                    label: "Disable Device • Pick the rusty lock".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Pop the lock clean! (-2 Threat, +2 Rep, +1 Antitoxin, +18s)".into(),
                },
                SceneChoice {
                    id: "patrol_med".into(),
                    label: "Medicine • Warm them up".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Beat back the chill. (-1 Threat, +1 Rep, +1 Warming Draught)".into(),
                },
            ],
            floor: 6,
            hostile_kind: None,
            hostile_count: 0,
        }),
        8 if kestrel_stage >= 1 => Some(ActiveScene {
            id: "recurring_kestrel_2".into(),
            title: "Kestrel Returns (Act II)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: if kestrel_ally { Attitude::Friendly } else { Attitude::Hostile },
            prompt: if kestrel_ally {
                "Kestrel waves! 'Huzzah, partner! Help me haul this wet loot and we split rich.'"
            } else {
                "Kestrel steps out with two thugs. 'Pay for Floor 3! Drop thy coin, delver!'"
            }.into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel2_coop".into(),
                    label: if kestrel_ally { "Team up • Split the loot" } else { "Diplomacy • Call a truce" }.into(),
                    skill: if kestrel_ally { None } else { Some(SkillId::Diplomacy) },
                    power: None,
                    dc: if kestrel_ally { 0 } else { 15 },
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Share +28s & +1 Alchemist's Fire. Kestrel praises thee! (+1 Rep)".into(),
                },
                SceneChoice {
                    id: "kestrel2_stealth".into(),
                    label: "Stealth • Sneak the prize".into(),
                    skill: Some(SkillId::Stealth),
                    power: None,
                    dc: 15,
                    virtue: None,
                    vice: None,
                    detail: "Slip past and grab +18s.".into(),
                },
                SceneChoice {
                    id: "kestrel2_duel".into(),
                    label: "Fight • Settle the score!".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Wrath),
                    detail: "Battle Kestrel's 2 thugs for +35s!".into(),
                },
            ],
            floor: 8,
            hostile_kind: Some(19),
            hostile_count: 2,
        }),
        12 => Some(ActiveScene {
            id: "recurring_barnaby_12".into(),
            title: "Old Barnaby’s Deep Cart".into(),
            speaker: "Old Barnaby".into(),
            portrait: "shop".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "A dwarf has dragged a hot cart twelve floors down. Somehow. 'Fire flasks! Hot cider! 12 silver!'".into(),
            choices: vec![
                SceneChoice {
                    id: "barnaby_buy".into(),
                    label: "Buy Bundle (12s)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "+1 Alchemist's Fire, +1 Warming Draught, +1 Antitoxin, +2 Bandages.".into(),
                },
                SceneChoice {
                    id: "barnaby_craft".into(),
                    label: "Craft • Fix his cart wheel".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 15,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Fix his wheel for a FREE bundle & full warmth!".into(),
                },
                SceneChoice {
                    id: "barnaby_haggle".into(),
                    label: "Diplomacy • Trade Warden tales".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 15,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Swap tales for +1 Warming Draught, +1 Smoke Bomb & Bell spot!".into(),
                },
            ],
            floor: 12,
            hostile_kind: None,
            hostile_count: 0,
        }),
        14 if kestrel_stage >= 1 => Some(ActiveScene {
            id: "recurring_kestrel_3".into(),
            title: "Kestrel’s Parting Gift (Act III)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: if kestrel_ally { Attitude::Helpful } else { Attitude::Unfriendly },
            prompt: if kestrel_ally {
                "Kestrel tosses thee a frosty pack. 'Past fourteen is too cold. Take my stash and ring Bell 20!'"
            } else {
                "Kestrel shivers by a dead fire. 'Alas, the deep wins. Warm me and take all my maps.'"
            }.into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel3_gift".into(),
                    label: if kestrel_ally { "Take partner's stash" } else { "Warm her & guide her out" }.into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "+35s, +1 Alchemist's Fire, +1 Warming Draught, +2 Rep, maps Floor 14.".into(),
                },
                SceneChoice {
                    id: "kestrel3_truth".into(),
                    label: "Sense Motive • Ask of the Last Kobold".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Humility),
                    vice: None,
                    detail: "Learn the Kobold King's secret. (+2 Insight, +1 Conviction, +25s)".into(),
                },
            ],
            floor: 14,
            hostile_kind: None,
            hostile_count: 0,
        }),
        _ => None,
    }
}

/// Multi-dimensional Dungeon Social & Exploration Vignettes (Floors 1-20!).
/// Cleanly exercises ALL 21 skills (including Swim, Jump, Climb, Craft, Perform, Survival, Arcana, DisableDevice).
pub fn dungeon_social_scene(floor: usize, variant: usize) -> ActiveScene {
    match variant % 5 {
        0 => ActiveScene {
            id: format!("dungeon_lost_child_{floor}"),
            title: "The Scared Child".into(),
            speaker: "Little Mara".into(),
            portrait: "pip".into(),
            location: "dungeon".into(),
            attitude: Attitude::Unfriendly,
            prompt: "A small child hugs a tin bell behind an icy pillar. 'Thou art a stranger! Stay back!'".into(),
            choices: vec![
                SceneChoice {
                    id: "calm_diplomacy".into(),
                    label: "Diplomacy • Speak gently".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12 + (floor as i32 / 4),
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Walk Mara to the lift. (+1 Rep, Kindness, +12s banked)".into(),
                },
                SceneChoice {
                    id: "calm_perform".into(),
                    label: "Perform • Sing a lullaby".into(),
                    skill: Some(SkillId::Perform),
                    power: None,
                    dc: 11 + (floor as i32 / 4),
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Calm her with song. (+1 Rep, +1 Conviction, +12s banked)".into(),
                },
                SceneChoice {
                    id: "calm_light".into(),
                    label: "Light Shaping • Light the dark".into(),
                    skill: None,
                    power: Some(PowerId::LightShaping),
                    dc: 11,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Warm light calms her fast. (+1 Rep, Charity, maps nearby)".into(),
                },
                SceneChoice {
                    id: "calm_ration".into(),
                    label: "Share food • Offer a snack (1 Food)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Spend 1 Food, no roll! (+1 Rep, Charity)".into(),
                },
                SceneChoice {
                    id: "leave_child".into(),
                    label: "Walk on • Leave her be".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Sloth),
                    detail: "Fie! Save time, no reward.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        1 => ActiveScene {
            id: format!("dungeon_treasure_hunter_{floor}"),
            title: "Ye Sly Treasure Hunter".into(),
            speaker: "Corin the Badger".into(),
            portrait: "crier".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "A grinning rogue rests his hand on a hidden wire. 'Help pry this chest! Fair split. Honest.'".into(),
            choices: vec![
                SceneChoice {
                    id: "hunter_sense".into(),
                    label: "Sense Motive • Spot the trap wire".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 13 + (floor as i32 / 4),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Call him out! Gain a map spot & +15s.".into(),
                },
                SceneChoice {
                    id: "hunter_bluff".into(),
                    label: "Bluff • 'The Warden is behind thee!'".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 13 + (floor as i32 / 4),
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "He flees fast, dropping +18s & +1 Bandage!".into(),
                },
                SceneChoice {
                    id: "hunter_sleight".into(),
                    label: "Sleight of Hand • Steal his key".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14 + (floor as i32 / 4),
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Swipe his key while he talks. (+22s, Greed — fight if caught!)".into(),
                },
                SceneChoice {
                    id: "hunter_diplomacy".into(),
                    label: "Diplomacy • Trade maps".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12 + (floor as i32 / 4),
                    virtue: Some(Virtue::Temperance),
                    vice: None,
                    detail: "He cuts the wire. Gain +10s & Bell spot.".into(),
                },
            ],
            floor,
            hostile_kind: Some(19),
            hostile_count: 1,
        },
        2 => ActiveScene {
            id: format!("dungeon_wounded_delver_{floor}"),
            title: "The Fallen Delver".into(),
            speaker: "Dying Scout".into(),
            portrait: "inn".into(),
            location: "dungeon".into(),
            attitude: Attitude::Friendly,
            prompt: "A hurt scout leans by the arch. 'Help me up, and I'll share the Warden's weakness...'".into(),
            choices: vec![
                SceneChoice {
                    id: "delver_medicine".into(),
                    label: "Medicine • Bind his wounds".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Save him! Learn the Warden's weak spot. (+2 Insight, Kindness, +1 Rep)".into(),
                },
                SceneChoice {
                    id: "delver_cure".into(),
                    label: "Cure • Heal him".into(),
                    skill: None,
                    power: Some(PowerId::Cure),
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Full heal! (+2 Insight, marks Bell, Kindness)".into(),
                },
                SceneChoice {
                    id: "delver_rob".into(),
                    label: "Rob him • Take his purse".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "+20s, +1 Bandage, -2 Rep, Greed. Fie!".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        3 => ActiveScene {
            id: format!("dungeon_broken_span_{floor}"),
            title: "The Icy Gap".into(),
            speaker: "Cracked Archway".into(),
            portrait: "shrine".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "An old lockbox sits across a dark icy gap. Verily, it looks slippery.".into(),
            choices: vec![
                SceneChoice {
                    id: "span_jump".into(),
                    label: "Jump • Leap the icy gap".into(),
                    skill: Some(SkillId::Jump),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Jump across! (+18s, +1 Alchemist's Fire)".into(),
                },
                SceneChoice {
                    id: "span_climb".into(),
                    label: "Climb • Cross the slick wall".into(),
                    skill: Some(SkillId::Climb),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Reach the box. (+16s, +1 Conviction; icy splash if thou slippest)".into(),
                },
                SceneChoice {
                    id: "span_disable".into(),
                    label: "Disable Device • Hook the lock".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: None,
                    vice: None,
                    detail: "Snag +18s & +1 Bandage from safety.".into(),
                },
                SceneChoice {
                    id: "span_move".into(),
                    label: "Move Object • Pull the box over".into(),
                    skill: None,
                    power: Some(PowerId::MoveObject),
                    dc: 12,
                    virtue: None,
                    vice: None,
                    detail: "Pull the box with thy mind. (+18s)".into(),
                },
                SceneChoice {
                    id: "span_skip".into(),
                    label: "Leave it • Keep moving".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "Safe and dry. No risk.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        _ => ActiveScene {
            id: format!("dungeon_flooded_cistern_{floor}"),
            title: "The Flooded Chest".into(),
            speaker: "Flooded Drain".into(),
            portrait: "shrine".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "A bronze chest glints under freezing water. An old anvil-stone rests beside it.".into(),
            choices: vec![
                SceneChoice {
                    id: "cistern_swim".into(),
                    label: "Swim • Dive for the chest".into(),
                    skill: Some(SkillId::Swim),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Grab +22s & +1 Warming Draught. (-10 heat on fail)".into(),
                },
                SceneChoice {
                    id: "cistern_craft".into(),
                    label: "Craft • Sharpen thy blade".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Sharpen thy steel on the anvil. (+2 Insight next fight, +12s)".into(),
                },
                SceneChoice {
                    id: "cistern_survival".into(),
                    label: "Survival • Block the icy flow".into(),
                    skill: Some(SkillId::Survival),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: None,
                    vice: None,
                    detail: "Drain the nook dry. (+16s, +20 heat)".into(),
                },
                SceneChoice {
                    id: "span_skip".into(),
                    label: "Keep boots dry • Move on".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "Keep thy toes warm. No risk.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
    }
}
