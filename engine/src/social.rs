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
            title: "The Clipped Silver".into(),
            speaker: "Sly Peddler".into(),
            portrait: "crier".into(),
            location: "town".into(),
            attitude: Attitude::Indifferent,
            prompt: "In Market Square a hooded peddler hawks 'blessed bell-charms' to frightened townsfolk, weighing coins with a shaved thumb.".into(),
            choices: vec![
                SceneChoice {
                    id: "expose".into(),
                    label: "Sense Motive • Expose the scam".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Catch the shaved weights (+1 Reputation, -1 Town Threat, crowd cheers).".into(),
                },
                SceneChoice {
                    id: "truth".into(),
                    label: "Truth-Reading • Compel confession".into(),
                    skill: None,
                    power: Some(PowerId::TruthReading),
                    dc: 12,
                    virtue: Some(Virtue::Humility),
                    vice: None,
                    detail: "Supernaturally reveal the fraud without a brawl (-1 Town Threat).".into(),
                },
                SceneChoice {
                    id: "market_perform".into(),
                    label: "Perform • Rally the square with a ballad".into(),
                    skill: Some(SkillId::Perform),
                    power: None,
                    dc: 12,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Draw the crowd away from the con (+12s busking, +1 Rep, -1 Town Threat).".into(),
                },
                SceneChoice {
                    id: "shakedown".into(),
                    label: "Intimidate • Take a cut of his purse".into(),
                    skill: Some(SkillId::Intimidate),
                    power: None,
                    dc: 13,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Demand hush silver (+14s, -1 Reputation, Greed).".into(),
                },
                SceneChoice {
                    id: "gossip".into(),
                    label: "Gather Info • Ask Hal for floor rumors".into(),
                    skill: Some(SkillId::GatherInfo),
                    power: None,
                    dc: 12,
                    virtue: None,
                    vice: None,
                    detail: "Learn a secret about the next floor's Warden and traps.".into(),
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
            prompt: "Beneath the Frozen Canal bridge, a shivering watchman clutches frostbitten hands beside an overturned lantern.".into(),
            choices: vec![
                SceneChoice {
                    id: "treat".into(),
                    label: "Medicine • Bind his frostbite".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Warm and bandage him (+1 Rep, -1 Town Threat, Captain Bram warms up).".into(),
                },
                SceneChoice {
                    id: "cure".into(),
                    label: "Cure • Mend him with Adept power".into(),
                    skill: None,
                    power: Some(PowerId::Cure),
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Supernatural healing (+1 Rep, -1 Town Threat, +10s gratitude).".into(),
                },
                SceneChoice {
                    id: "warm".into(),
                    label: "Fire Shaping • Rekindle his brazier".into(),
                    skill: None,
                    power: Some(PowerId::FireShaping),
                    dc: 11,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Flare the ice-choked brazier (+1 Rep, -1 Town Threat, Charity).".into(),
                },
                SceneChoice {
                    id: "loot".into(),
                    label: "Sleight of Hand • Lift his watch-seal".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Steal his silver badge (+16s, Greed — watch combat if caught!).".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(21),
            hostile_count: 1,
        }),
        'G' => Some(ActiveScene {
            id: "town_watchpost".into(),
            title: "The Gatehouse Ledger".into(),
            speaker: "Captain Bram".into(),
            portrait: "bram".into(),
            location: "town".into(),
            attitude: Attitude::Unfriendly,
            prompt: format!(
                "Captain Bram taps the curfew bell. '{}' bells returned, Town Threat {}, and still the alleys stir. State thy business.",
                bells, town_threat
            ),
            choices: vec![
                SceneChoice {
                    id: "diplomacy".into(),
                    label: "Diplomacy • Offer Watch intelligence".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Improve Bram's Attitude, lower Town Threat (-1), and earn +12s.".into(),
                },
                SceneChoice {
                    id: "bluff".into(),
                    label: "Bluff • Claim Shrine writ of passage".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "Talk your way into the Watch armory ledger (+8s & Stronghouse shift tip).".into(),
                },
                SceneChoice {
                    id: "patrol_bounty".into(),
                    label: "Confront • Clear the alley footpads (Combat)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Engage 2 Street Footpads right outside the post (-2 Town Threat & 25s bounty!).".into(),
                },
            ],
            floor: 0,
            hostile_kind: Some(20),
            hostile_count: 2,
        }),
        'Y' => Some(ActiveScene {
            id: if night { "town_alley_muggers" } else { "town_guild_alley" }.into(),
            title: if night { "Knives in Guild Alley" } else { "Vex’s Back-Alley Stall" }.into(),
            speaker: if night { "Alley Cutpurse" } else { "Vex the Fence" }.into(),
            portrait: "vex".into(),
            location: "town".into(),
            attitude: if night { Attitude::Hostile } else { Attitude::Unfriendly },
            prompt: if night {
                "Two lanternless figures step out from behind rain barrels, blades glinting. 'Half thy purse, delver, or we test thy leather.'"
            } else {
                "Vex leans in a shadowed doorway, rolling a brass lockpick across his knuckles. 'Looking for shortcuts, or looking to offload quiet silver?'"
            }.into(),
            choices: if night {
                vec![
                    SceneChoice {
                        id: "fight_muggers".into(),
                        label: "Draw steel • Fight the muggers!".into(),
                        skill: None,
                        power: None,
                        dc: 0,
                        virtue: None,
                        vice: Some(Vice::Wrath),
                        detail: "Real street combat against 2 Alley Cutpurses (-2 Town Threat on win).".into(),
                    },
                    SceneChoice {
                        id: "intimidate_muggers".into(),
                        label: "Intimidate • Stare them down".into(),
                        skill: Some(SkillId::Intimidate),
                        power: None,
                        dc: 14,
                        virtue: None,
                        vice: None,
                        detail: "Send them scurrying (-1 Town Threat, +1 Rep, +6s dropped).".into(),
                    },
                    SceneChoice {
                        id: "bluff_muggers".into(),
                        label: "Bluff • 'Captain Bram is two steps behind me.'".into(),
                        skill: Some(SkillId::Bluff),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Scatter them without drawing blood (-1 Town Threat).".into(),
                    },
                    SceneChoice {
                        id: "stealth_muggers".into(),
                        label: "Acrobatics / Stealth • Slip the alley".into(),
                        skill: Some(SkillId::Acrobatics),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Vault the rain barrels and vanish untouched.".into(),
                    },
                ]
            } else {
                vec![
                    SceneChoice {
                        id: "fence_deal".into(),
                        label: "Diplomacy • Trade rumors & black-market gear".into(),
                        skill: Some(SkillId::Diplomacy),
                        power: None,
                        dc: 13,
                        virtue: None,
                        vice: None,
                        detail: "Win Vex over for a Smoke Bomb, Bandage, and Stronghouse tip.".into(),
                    },
                    SceneChoice {
                        id: "fence_mind".into(),
                        label: "Mind Touch • Read Vex’s secret stash".into(),
                        skill: None,
                        power: Some(PowerId::MindTouch),
                        dc: 13,
                        virtue: None,
                        vice: Some(Vice::Envy),
                        detail: "Pluck a hidden lock-clue straight from his thoughts (+15s).".into(),
                    },
                    SceneChoice {
                        id: "fence_raid".into(),
                        label: "Intimidate • Shakedown Vex’s cache (Risk Combat)".into(),
                        skill: Some(SkillId::Intimidate),
                        power: None,
                        dc: 16,
                        virtue: None,
                        vice: Some(Vice::Greed),
                        detail: "Demand his stolen coin (+22s), or fight his alley guards!".into(),
                    },
                ]
            },
            floor: 0,
            hostile_kind: Some(19),
            hostile_count: 2,
        }),
        'V' if !stronghouse_raided => Some(ActiveScene {
            id: "town_stronghouse".into(),
            title: "The Collector’s Stronghouse".into(),
            speaker: "Iron-Bound Door".into(),
            portrait: "bank".into(),
            location: "town".into(),
            attitude: Attitude::Hostile,
            prompt: "A tax-collector who hoards bells from grieving families keeps a vaulted stronghouse off East Lane. A Night Watchman patrols the porch.".into(),
            choices: vec![
                SceneChoice {
                    id: "heist_stealth".into(),
                    label: "Disable Device • Clean Raid".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 15,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Crack the strongbox unseen (+40s, +2 bandages, +1 Thieves' Picks). Combat if caught!".into(),
                },
                SceneChoice {
                    id: "heist_return".into(),
                    label: "Search + Charity • Return stolen heirlooms".into(),
                    skill: Some(SkillId::Search),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Return heirlooms to Bell-Ringer's Row (-2 Town Threat, +2 Rep, +15s & lifts Express Shortcut!).".into(),
                },
                SceneChoice {
                    id: "heist_force".into(),
                    label: "Force the door • Raid openly (Watch Combat!)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Wrath),
                    detail: "Fight the Night Watchman guarding the stronghouse for +45s!".into(),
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
            prompt: "Frosted handbells hang silent above every doorframe. Widow Martha watches you from her stoop, clutching a cracked tuning fork.".into(),
            choices: vec![
                SceneChoice {
                    id: "comfort".into(),
                    label: "Diplomacy • Comfort her & share news from below".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Ease her grief (+1 Reputation, Kindness, +1 Conviction blessing).".into(),
                },
                SceneChoice {
                    id: "craft_bell".into(),
                    label: "Craft • Mend her tuning fork".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Repair the bronze tines (she gifts you hot rations, Warming Draught & +10s).".into(),
                },
                SceneChoice {
                    id: "arcana_bell".into(),
                    label: "Arcana • Attune to the silent handbells".into(),
                    skill: Some(SkillId::Arcana),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: None,
                    detail: "Sense the harmony of the next floor (+2 Insight on next Warden!).".into(),
                },
                SceneChoice {
                    id: "martha_heart".into(),
                    label: "Heart Shaping • Warm her grieving hearth".into(),
                    skill: None,
                    power: Some(PowerId::HeartShaping),
                    dc: 11,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Supernatural solace (+2 Reputation, +1 Conviction, Warming Draught).".into(),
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
            title: "Kestrel, Rival Delver (Act I)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: Attitude::Unfriendly,
            prompt: "A sly treasure hunter leans against a bronze pipe, tossing a stolen bell-clapper. 'Beat thee to Floor 3! Partner up for the mint vaults, or race me to the bottom?'".into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel_partner".into(),
                    label: "Diplomacy • Propose an honest split".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Temperance),
                    vice: None,
                    detail: "Make Kestrel an ally (+12s, Bell marked, helps you on Floor 8 & 14!).".into(),
                },
                SceneChoice {
                    id: "kestrel_outwit".into(),
                    label: "Bluff • Send her chasing a fake vault".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "Claim her stash (+20s & Alchemist's Fire), making her a fierce rival!".into(),
                },
                SceneChoice {
                    id: "kestrel_pick".into(),
                    label: "Sleight of Hand • Lift her spare Smoke Bomb".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Snag +1 Smoke Bomb and +16s cleanly (duel if caught!).".into(),
                },
            ],
            floor: 3,
            hostile_kind: Some(19),
            hostile_count: 1,
        }),
        6 => Some(ActiveScene {
            id: "recurring_watch_patrol_6".into(),
            title: "The Trapped Watchman Patrol".into(),
            speaker: "Sergeant Aldric".into(),
            portrait: "bram".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "Two Hearthcross Watchmen are pinned behind a collapsed cistern ironwork grille, ice creeping up their boots. 'Captain Bram sent us after smugglers—lend a hand!'".into(),
            choices: vec![
                SceneChoice {
                    id: "patrol_climb".into(),
                    label: "Climb • Scale the frozen shaft & drop the latch".into(),
                    skill: Some(SkillId::Climb),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Free the patrol (-2 Town Threat, +2 Rep, Bram Attitude improves, +20s!).".into(),
                },
                SceneChoice {
                    id: "patrol_disable".into(),
                    label: "Disable Device • Pick the rusted sluice lock".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Open the grille cleanly (-2 Town Threat, +2 Rep, +1 Antitoxin & +18s).".into(),
                },
                SceneChoice {
                    id: "patrol_med".into(),
                    label: "Medicine • Treat their hypothermia through the bars".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Steady them until they pry free (-1 Town Threat, +1 Rep, +1 Warming Draught).".into(),
                },
            ],
            floor: 6,
            hostile_kind: None,
            hostile_count: 0,
        }),
        8 if kestrel_stage >= 1 => Some(ActiveScene {
            id: "recurring_kestrel_2".into(),
            title: "Kestrel at the Cistern Lock (Act II)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: if kestrel_ally { Attitude::Friendly } else { Attitude::Hostile },
            prompt: if kestrel_ally {
                "Kestrel waves from a dry arch! 'Kept my word, partner. Found a flooded cache below—help me haul it and we both walk away rich.'"
            } else {
                "Kestrel steps out with two hired blades. 'Still owe thee for Floor 3, delver. Drop thy coin or settle it right here!'"
            }.into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel2_coop".into(),
                    label: if kestrel_ally { "Accept split • Haul cache together" } else { "Diplomacy • Call a truce" }.into(),
                    skill: if kestrel_ally { None } else { Some(SkillId::Diplomacy) },
                    power: None,
                    dc: if kestrel_ally { 0 } else { 15 },
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Share +28 silver, +1 Alchemist's Fire, and Kestrel spreads good word in town (+1 Rep).".into(),
                },
                SceneChoice {
                    id: "kestrel2_stealth".into(),
                    label: "Stealth • Slip past with the prize".into(),
                    skill: Some(SkillId::Stealth),
                    power: None,
                    dc: 15,
                    virtue: None,
                    vice: None,
                    detail: "Evade trouble and pocket +18 silver.".into(),
                },
                SceneChoice {
                    id: "kestrel2_duel".into(),
                    label: "Draw steel • Settle the rivalry!".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Wrath),
                    detail: "Fight Kestrel's pair of cutpurses for +35s!".into(),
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
            prompt: "Somehow a dwarven pack-peddler has hauled a brazier cart twelve floors beneath Hearthcross! 'Alchemist's Fire, Warming Draughts, hot cider—only 12 silver for a bundle!'".into(),
            choices: vec![
                SceneChoice {
                    id: "barnaby_buy".into(),
                    label: "Buy Deep Bundle (12 silver)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "Gain +1 Alchemist's Fire, +1 Warming Draught, +1 Antitoxin & +2 Bandages!".into(),
                },
                SceneChoice {
                    id: "barnaby_craft".into(),
                    label: "Craft • Repair his cracked wheel-axle".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 15,
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Fix his cart for a FREE Deep Bundle + full warmth!".into(),
                },
                SceneChoice {
                    id: "barnaby_haggle".into(),
                    label: "Diplomacy • Swap Warden tales for supplies".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 15,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Trade lore for +1 Warming Draught, +1 Smoke Bomb & Bell location!".into(),
                },
            ],
            floor: 12,
            hostile_kind: None,
            hostile_count: 0,
        }),
        14 if kestrel_stage >= 1 => Some(ActiveScene {
            id: "recurring_kestrel_3".into(),
            title: "Kestrel’s Final Gambit (Act III)".into(),
            speaker: "Kestrel the Fox".into(),
            portrait: "vex".into(),
            location: "dungeon".into(),
            attitude: if kestrel_ally { Attitude::Helpful } else { Attitude::Unfriendly },
            prompt: if kestrel_ally {
                "Kestrel tosses you a frost-sealed satchel before the Forge threshold. 'Too cold past fourteen for my blood. Take my stash and ring that twentieth bell for Hearthcross!'"
            } else {
                "Kestrel sits exhausted by a dead brazier, shivering. 'Alright, alright—the deep floors win. Share a little warmth and I'll give thee every map note I drew.'"
            }.into(),
            choices: vec![
                SceneChoice {
                    id: "kestrel3_gift".into(),
                    label: if kestrel_ally { "Accept partner's cache" } else { "Share warmth & escort her to lift" }.into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "+35 silver, +1 Alchemist's Fire, +1 Warming Draught, +2 Rep & maps Floor 14!".into(),
                },
                SceneChoice {
                    id: "kestrel3_truth".into(),
                    label: "Sense Motive / Mind Probe • Ask about the Last Kobold".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 14,
                    virtue: Some(Virtue::Humility),
                    vice: None,
                    detail: "Learn the Kobold King's secret (+2 Insight & +1 Conviction + 25s).".into(),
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
            prompt: "Huddled behind a frost-rimed pillar, a small child clutches a tin bell and refuses to step into the dark hall. 'The echo sounds like my brother—I won't go with a stranger!'".into(),
            choices: vec![
                SceneChoice {
                    id: "calm_diplomacy".into(),
                    label: "Diplomacy • Earn her trust gently".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12 + (floor as i32 / 4),
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Lead Mara safely to the lift (+1 Rep, Kindness, +12s banked gratitude).".into(),
                },
                SceneChoice {
                    id: "calm_perform".into(),
                    label: "Perform • Sing a Hearthcross lullaby".into(),
                    skill: Some(SkillId::Perform),
                    power: None,
                    dc: 11 + (floor as i32 / 4),
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Soothe her fear with song (+1 Rep, +1 Conviction, +12s banked).".into(),
                },
                SceneChoice {
                    id: "calm_light".into(),
                    label: "Light Shaping • Chase back the shadows".into(),
                    skill: None,
                    power: Some(PowerId::LightShaping),
                    dc: 11,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Warm light calms her instantly (+1 Rep, Charity, reveals nearby halls).".into(),
                },
                SceneChoice {
                    id: "calm_ration".into(),
                    label: "Share a ration • Coax her out (1 Food)".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: Some(Virtue::Charity),
                    vice: None,
                    detail: "Spend 1 Food to win her trust without rolling (+1 Rep, Charity).".into(),
                },
                SceneChoice {
                    id: "leave_child".into(),
                    label: "Leave her be • Press on alone".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Sloth),
                    detail: "Save time, no reward.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        1 => ActiveScene {
            id: format!("dungeon_treasure_hunter_{floor}"),
            title: "The Sly Treasure Hunter".into(),
            speaker: "Corin the Badger".into(),
            portrait: "crier".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "A grinning delver leans over a frost-sealed coffer, palm resting on a hidden wire. 'Well met! Help me pry this lid—I'll split the silver straight down the middle. Honest.'".into(),
            choices: vec![
                SceneChoice {
                    id: "hunter_sense".into(),
                    label: "Sense Motive • Spot his rigged wire".into(),
                    skill: Some(SkillId::SenseMotive),
                    power: None,
                    dc: 13 + (floor as i32 / 4),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Call his bluff! He hands over a floor landmark & 15 silver.".into(),
                },
                SceneChoice {
                    id: "hunter_bluff".into(),
                    label: "Bluff • 'The Warden is right behind you.'".into(),
                    skill: Some(SkillId::Bluff),
                    power: None,
                    dc: 13 + (floor as i32 / 4),
                    virtue: None,
                    vice: Some(Vice::Pride),
                    detail: "He bolts down the hall, dropping 18 silver and a bandage!".into(),
                },
                SceneChoice {
                    id: "hunter_sleight".into(),
                    label: "Sleight of Hand • Lift his coffer key".into(),
                    skill: Some(SkillId::SleightOfHand),
                    power: None,
                    dc: 14 + (floor as i32 / 4),
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "Pocket his key while he talks (+22s, Greed). Combat if spotted!".into(),
                },
                SceneChoice {
                    id: "hunter_diplomacy".into(),
                    label: "Diplomacy • Trade map notes honestly".into(),
                    skill: Some(SkillId::Diplomacy),
                    power: None,
                    dc: 12 + (floor as i32 / 4),
                    virtue: Some(Virtue::Temperance),
                    vice: None,
                    detail: "He disarms the wire himself; both share +10s and bell location.".into(),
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
            prompt: "A Hearthcross scout lies slumped against the arch, blood freezing on his sleeve. 'The Warden ahead... hits like a hammer. Help me stand, and I'll tell thee its weakness...'".into(),
            choices: vec![
                SceneChoice {
                    id: "delver_medicine".into(),
                    label: "Medicine • Stabilize and bind his wounds".into(),
                    skill: Some(SkillId::Medicine),
                    power: None,
                    dc: 13,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Save him! Learn the Warden's blind spot (+2 Insight, Kindness, +1 Rep).".into(),
                },
                SceneChoice {
                    id: "delver_cure".into(),
                    label: "Cure • Restore him with Adept power".into(),
                    skill: None,
                    power: Some(PowerId::Cure),
                    dc: 12,
                    virtue: Some(Virtue::Kindness),
                    vice: None,
                    detail: "Full recovery (+2 Insight, reveals Bell on map, Kindness).".into(),
                },
                SceneChoice {
                    id: "delver_rob".into(),
                    label: "Take his purse and walk away".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: Some(Vice::Greed),
                    detail: "+20 silver and 1 bandage, -2 Reputation, Greed.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        3 => ActiveScene {
            id: format!("dungeon_broken_span_{floor}"),
            title: "The Sunken Vault Niche".into(),
            speaker: "Cracked Archway".into(),
            portrait: "shrine".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "Across a narrow chasm of black water sits an ancient bell-founder's strongbox, its iron latch crusted with rime.".into(),
            choices: vec![
                SceneChoice {
                    id: "span_jump".into(),
                    label: "Jump / Acrobatics • Leap the icy chasm".into(),
                    skill: Some(SkillId::Jump),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Clear the gap cleanly (+18 silver + 1 Alchemist's Fire).".into(),
                },
                SceneChoice {
                    id: "span_climb".into(),
                    label: "Climb • Traverse the slick stone wall".into(),
                    skill: Some(SkillId::Climb),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Reach the box (+16 silver, +1 Conviction on success; cold splash on fail).".into(),
                },
                SceneChoice {
                    id: "span_disable".into(),
                    label: "Disable Device • Hook and pick the lock from safety".into(),
                    skill: Some(SkillId::DisableDevice),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: None,
                    vice: None,
                    detail: "Retrieve +18 silver and a bandage safely.".into(),
                },
                SceneChoice {
                    id: "span_move".into(),
                    label: "Move Object • Pull the box across with power".into(),
                    skill: None,
                    power: Some(PowerId::MoveObject),
                    dc: 12,
                    virtue: None,
                    vice: None,
                    detail: "Telekinetically retrieve the strongbox (+18 silver).".into(),
                },
                SceneChoice {
                    id: "span_skip".into(),
                    label: "Leave it • Keep moving".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "No risk, no time lost.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
        _ => ActiveScene {
            id: format!("dungeon_flooded_cistern_{floor}"),
            title: "The Submerged Bell-Relic".into(),
            speaker: "Flooded Sluice".into(),
            portrait: "shrine".into(),
            location: "dungeon".into(),
            attitude: Attitude::Indifferent,
            prompt: "Through crystal-clear freezing cistern water, a bronze offering-coffer glints beside an old smith's forge-plate.".into(),
            choices: vec![
                SceneChoice {
                    id: "cistern_swim".into(),
                    label: "Swim • Plunge in and haul the coffer".into(),
                    skill: Some(SkillId::Swim),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: Some(Virtue::Diligence),
                    vice: None,
                    detail: "Retrieve +22 silver and 1 Warming Draught (-10 heat on fail).".into(),
                },
                SceneChoice {
                    id: "cistern_craft".into(),
                    label: "Craft • Temper thy weapon on the blue anvil-stone".into(),
                    skill: Some(SkillId::Craft),
                    power: None,
                    dc: 13 + (floor as i32 / 5),
                    virtue: Some(Virtue::Patience),
                    vice: None,
                    detail: "Hone a razor edge (+2 Insight on next duel & +12 silver).".into(),
                },
                SceneChoice {
                    id: "cistern_survival".into(),
                    label: "Survival • Divert the icy current cleanly".into(),
                    skill: Some(SkillId::Survival),
                    power: None,
                    dc: 12 + (floor as i32 / 5),
                    virtue: None,
                    vice: None,
                    detail: "Drain the alcove safely (+16s & restores +20 heat).".into(),
                },
                SceneChoice {
                    id: "span_skip".into(),
                    label: "Keep boots dry • Move on".into(),
                    skill: None,
                    power: None,
                    dc: 0,
                    virtue: None,
                    vice: None,
                    detail: "No risk, no time lost.".into(),
                },
            ],
            floor,
            hostile_kind: None,
            hostile_count: 0,
        },
    }
}
