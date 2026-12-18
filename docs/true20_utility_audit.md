# Twenty Below 3.0 — Algorithmic True20 Skill, Power & Feat Utility Audit

Generated directly from `engine/src/paths.rs::utility_audit()` across all **11 True20 Role-Paths** (Fighter, Defender, Frost-Reaver, Bell-Knight, Frost-Strider, Wizard, Cleric, Mind-Seer, Bell-Skald, Thief, Assassin).

- **High Utility (Every-run core hooks):** 79
- **Active Utility (Clean encounter / passive / tactical hooks):** 67
- **Honest "Does Not Shine" List (Official book options intentionally excluded or cleanly adapted):** 10

## 1. High Utility Abilities (Most Impactful)

| Category | Ability | Paths | Score | Live Engine Hooks / Rationale |
|---|---|---:|---:|---|
| Skill | **Bluff** | 6 | 4/5 | Combat Feint, Parley Bluff, Aggravate/Taunt, Gatehouse writ, Corin/Kestrel scenes |
| Skill | **Diplomacy** | 8 | 5/5 | Combat Parley, Hearthcross Attitudes, Garrick discount, Town/Dungeon scenes, Kestrel & Barnaby |
| Skill | **Disable Device** | 2 | 4/5 | Corridor trap disarm, Stronghouse clean raid, Sunken Vault strongbox, Trapped Patrol (+Thieves' Picks) |
| Skill | **Gather Info** | 9 | 4/5 | Resident Floor Intel (auto-Assess next Warden!), Market gossip, Well-Informed |
| Skill | **Intimidate** | 7 | 4/5 | Combat Demoralize, Parley Intimidate, Alley muggers, Shakedowns |
| Skill | **Medicine** | 6 | 4/5 | Bandage 2-step heal (DC 15), Frozen Watchman, Fallen Delver, Trapped Watch Patrol |
| Skill | **Notice** | 11 | 5/5 | Ambush Surprise checks, Initiative tiebreak, Trap warning, Familiar/LightSleeper synergy |
| Skill | **Perform** | 1 | 4/5 | Bard Inspire (+Atk/Dmg/Saves), Combat Fascinate, Hearthcross Busking (Market/Inn silver & Attitude) |
| Skill | **Search** | 6 | 4/5 | Glass-stair trap spotting (+Search/2), Corridor Search/Disarm, Stronghouse heirloom return |
| Skill | **Sense Motive** | 11 | 5/5 | Combat Assessment (Codex saves +2 Insight), Peddler scam, Kestrel/Corin wire, Double tells |
| Skill | **Stealth** | 5 | 5/5 | Corridor Stealth (clear patrols + Ambush flat-footed), Stronghouse raid, Alley muggers, Sneak Attack |
| Skill | **Survival** | 8 | 5/5 | Cold exposure checks (+2/+4), Wild Empathy (Beast Parley), Trailblazer, Track Warden |
| Feat | **Attack Focus** | 6 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Attack Specialization** | 5 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Cleave** | 3 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Tough** | 5 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Endurance** | 4 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Accurate Attack** | 2 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Improved Critical** | 5 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Dodge Focus** | 5 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Assessment** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Greater Attack Focus** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Tireless** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Greater Attack Specialization** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **All-Out Attack** | 3 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Power Attack** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Improved Defense** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Armored Counterattack** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Defensive Attack** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Counterattack Opportunity** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Indomitable** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Draining Defense** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Uncanny Dodge** | 6 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Rage** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Great Cleave** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Favored Opponent** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Lucky** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Cure** | 2 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Smite Opponent** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Supernatural Weapon** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Ghost Touch** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Wild Empathy** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Point Blank Shot** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Precise Shot** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Improved Precise Shot** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Ranged Pin** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Fire Shaping** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Elemental Blast** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Light Shaping** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Second Sight** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Ward** | 3 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Cold Shaping** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Empower** | 3 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Drain Vitality** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Canny Dodge (WIS)** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Sense Minds** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Psychic Shield** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Psychic Weapon** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Mind Reading** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Bliss** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Psychic Blast** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Calm** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Sleep** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Pain** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Widen Power (Psychic Blast)** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Power | **Dominate** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Severance** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Inspire** | 1 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Fascinate** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Heart Reading** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Heart Shaping** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Suggestion** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Power | **Mass Suggestion** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Defensive Roll** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Evasion** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Sneak Attack** | 2 | 5/5 | Core every-round combat math, AoE, healing, or signature action |
| Feat | **Fast Feint** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Improved Evasion** | 1 | 4/5 | Active tactical trigger in combat, parley, or exploration |
| Feat | **Crippling Strike** | 2 | 4/5 | Active tactical trigger in combat, parley, or exploration |

## 2. Active Utility Abilities (Cleanly Hooked Without Over-Engineering)

| Category | Ability | Paths | Score | Live Engine Hooks / Rationale |
|---|---|---:|---:|---|
| Skill | **Acrobatics** | 4 | 3/5 | Black-ice footing save, Flooded Vault balance ledge, Alley slip |
| Skill | **Arcana** | 5 | 3/5 | Bell-Ringer's Row handbell attunement, Saint niches, Riddle altar resonance |
| Skill | **Climb** | 8 | 3/5 | Sunken Vault chasm ledge, Trapped Watch Patrol shaft, Flooded Vault wall-climb |
| Skill | **Concentration** | 3 | 2/5 | Casting focus check under Wound penalty & Echo lock clarity |
| Skill | **Craft** | 9 | 3/5 | Widow Martha tuning fork, Blue Anvil blade temper, Barnaby haggle |
| Skill | **Escape Artist** | 3 | 3/5 | Combat Retreat check, Alley escape |
| Skill | **Jump** | 3 | 3/5 | Flooded Vault chasm leap, Sunken Vault span |
| Skill | **Sleight of Hand** | 3 | 3/5 | Watch-seal lift, Corin/Kestrel key lift |
| Skill | **Swim** | 4 | 2/5 | Flooded Cistern sunken bell-relic dive (Floor 4/9/14 vignette) |
| Feat | **Weapon Training** | 6 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Armor Training (Light)** | 9 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Shield Training** | 4 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Quick Draw** | 4 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Great Fortitude** | 4 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Improved Initiative** | 3 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Iron Will** | 5 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Armor Training (Heavy)** | 3 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Interpose** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Aggravate** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Diehard** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Improved Speed** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Second Chance (Traps)** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Dedicated** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Overrun** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Seize Initiative** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Spirited Charge** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Track** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Frost-Owl Familiar** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Trailblazer** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Far Shot** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Beast Link** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Trackless** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Nature Reading** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Enhance Ability** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Elemental Weapon** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Mind Touch** | 3 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Body Control** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Move Object** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Elemental Resistance** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Supernatural Focus (Blast)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Truth-Reading** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Skill Focus (Medicine)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Supernatural Focus (Cure)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Skill Focus (Diplomacy)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Mind Over Body** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Mind Probe** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Psychic Trap** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Supernatural Focus (Psychic Blast)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Psychic Reflection** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Mind Shaping** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Attractive** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Eidetic Memory** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Taunt** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Suggestion (Perform)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Well-Informed** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Set-Up** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Object Reading** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Second Chance (Mental)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Power | **Scrying** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Skill Mastery** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Skill Focus (Disable Device)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Skill Focus (Search)** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Improvised Tools** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Lightning Reflexes** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Hide in Plain Sight** | 2 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Connected** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |
| Feat | **Light Sleeper** | 1 | 3/5 | Reliable passive bonus, save reroll, or specialized encounter hook |

## 3. Honest "Does Not Shine" List (Solo Winter Dungeon Exclusions)

| Category | Ability | Paths | Score | Live Engine Hooks / Rationale |
|---|---|---:|---:|---|
| Book Skill | **Ride** | 0 | 0/5 | No mounts or cavalry in a solo vertical well-dungeon crawl. |
| Book Skill | **Handle Animal** | 0 | 0/5 | No pack animals or stables; Ranger's Wild Empathy & Frost-Owl Familiar cover dungeon beasts cleanly. |
| Book Skill | **Disguise** | 0 | 0/5 | Solo delver identity is known in Hearthcross; Stealth and Bluff already cover infiltration cleanly. |
| Book Skill | **Language** | 0 | 0/5 | Hearthcross and the twenty bells share one tongue; Arcane/Riddle locks use Arcana & Truth-Reading. |
| Book Skill | **Drive / Pilot** | 0 | 0/5 | No vehicles in medieval winter Hearthcross. |
| Book Feat | **Vehicular Combat (Paladin Lv 6)** | 0 | 0/5 | Official Paladin Lv 6 assumes mounted warhorse; cleanly adapted to Shield Training in Bell-Knight. |
| Book Feat | **Mounted Combat / Ride-By Attack** | 0 | 0/5 | Corridors and cage lifts preclude mounted combat. |
| Book Feat | **Leadership / Sidekick (large retinues)** | 0 | 0/5 | Twenty Below is a tight solo delver experience (Ranger gets a clean Frost-Owl Familiar bonus instead). |
| Book Feat | **Two-Weapon Fighting (dual-mesh)** | 0 | 0/5 | Single main-hand + shield/focus rig; Ranger/Thief precision & extra damage feats model fast offense cleanly. |
| Book Power | **Plane Shift / Teleport (long-range)** | 0 | 0/5 | Would break the 20-bell lift & return-cord economy; Scrying & Object Reading provide kosher high-level utility instead. |

