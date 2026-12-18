# True20 Rules & Mechanics (Twenty Below 3.0)

Twenty Below 3.0 implements a transparent, solo-tuned simulation faithful to **True20 Adventure Roleplaying (Revised Edition)**, **True20 Fantasy Paths**, and the **True20 Bestiary**, anchored to **11 predetermined 20-level Role-Paths** with curated branching Milestone Forks at Levels 5, 10, and 15.

## 1. Building a Hero: 11 Role-Paths, Backgrounds, Nature & Ironbell Mode

Choose one of **11 Role-Paths** across Warrior, Adept, Expert, and official multiclass hybrids:

| Path | Official True20 Basis | Combat (Lv 20) | Strong Save | Power Ability | Core Ability | Signature Progression |
| --- | --- | --- | --- | --- | --- | --- |
| **Fighter** | Warrior 20 | +20 | Fort | — | **Determination** | Power Attack, Accurate, Cleave, Improved Critical, Weapon Mastery |
| **Defender** | Warrior 20 | +20 | Fort | — | **Determination** | Heavy Armor, Armored Counterattack, Riposte, Indomitable, Draining Defense |
| **Frost-Reaver** | Barbarian (Warrior 20) | +20 | Fort | — | **Determination** | Greataxe Rage (+Atk/Dmg/Tough/Will, -2 Def), Improved Speed, Endurance, Tireless, Great Cleave |
| **Bell-Knight** | Paladin (Warrior 17 / Adept 3) | +18 | Fort (+Will) | WIS | **Determination** | Heavy Plate, Smite Opponent, Cure (Lv 5), Supernatural Weapon (Lv 10), Ghost Touch (Lv 15), Lucky |
| **Frost-Strider** | Ranger (Warrior 17 / Adept 3) | +18 | Fort (+Ref) | WIS | **Determination** | Longbow precision (Point Blank / Precise / Improved Precise), Track, Wild Empathy, Familiar, Trailblazer, Ranged Pin |
| **Wizard** | Adept 20 | +10 | Will | INT | **The Talent** | AoE Fire & Cold Shaping, Elemental Blast, Light Shaping, Second Sight, Ward, Move Object |
| **Cleric** | Adept 20 | +10 | Will | WIS | **The Talent** | Cure, Ward, Truth-Reading, Mind Touch, Drain Vitality, Heavy Armor, Town Diplomacy |
| **Mind-Seer** | Psion (Adept 20) | +10 | Will | CHA | **The Talent** | Canny Dodge (WIS→Def), Sense Minds, Psychic Shield/Weapon, Widened AoE Psychic Blast, Bliss, Sleep, Pain, Dominate, Severance |
| **Bell-Skald** | Bard (Expert 14 / Adept 6) | +13 | Will (+Ref) | CHA | **Expertise** | Perform, Inspire (+1..+4 Atk/Dmg/Saves), Fascinate, Heart Reading/Shaping, Suggestion, Object Reading, Scrying, AoE Mass Suggestion |
| **Thief** | Expert 20 | +15 | Ref | — | **Expertise** | Disable Device, Search, Evasion, Improved Evasion, Fast Feint, Sneak Attack, Hide in Plain Sight |
| **Assassin** | Expert 20 | +15 | Ref | — | **Expertise** | Sneak Attack, Assessment, Uncanny Dodge, Improved Initiative, Crippling Strike |

- **Branching Milestone Forks (Lv 5, 10, 15):** At Levels 5, 10, and 15, the Shrine lets you accept the canonical path feat (`Option A`) or pick a curated kosher True20 alternative (`Option B`).
- **6 Backgrounds:** Human, Haffin (Small), Dvegar, Alfar, Gnodar (Small), Orig'kar.
- **14 Nature Traits:** 7 Virtues & 7 Vices; honoring your Nature in scenes restores Conviction.
- **21 Live Skills:** Acrobatics, Arcana, Bluff, Climb, Concentration, Craft, Diplomacy, Disable Device, Escape Artist, Gather Info, Intimidate, Jump, Medicine, Notice, **Perform**, Search, Sense Motive, Sleight of Hand, Stealth, Survival, Swim. See [docs/true20_utility_audit.md](true20_utility_audit.md) for the full algorithmic utility audit and honest "Does Not Shine" list.
- **Ironbell Mode & Turn-Par Medals:** Optional challenge toggle during hero creation that disables Conviction Rewind, raises deep-floor chill by +1, and awards an **Ironbell Ribbon** alongside your Dawn **Turn-Par Medal** (`Gold Bell-Runner` ≤ 450 turns, `Silver Watch-Bearer` ≤ 750 turns, `Bronze Thaw-Bringer`).

## 2. Combat, Multi-Foe Packs, AoE, Consumables & Boss Phases

- **Initiative & Surprise Rounds:** Every fight rolls Initiative (`d20 + DEX + Improved/Seize Initiative + Quick Draw + Sense Minds`) and checks Notice/Sense Motive for a **Surprise Round** (foe flat-footed) or **Ambushed** warning.
- **Multi-Foe Targeting & AoE:** Packs of 1–3 foes stand together on the carpet. Press `Tab` or click `Target ›` to switch front target freely without spending a turn. **AoE Powers** (`Fire Shaping`, `Cold Shaping`, `Psychic Blast`, `Mass Suggestion`) strike the active target AND splash across all standing flankers with individual saves.
- **Multi-Phase Milestone Wardens:** Wardens on Floors 5, 10, 15, and 20 (**The Last Kobold**) transition through Phases 1 → 2 → 3 as they take wounds (including the Kobold King's Phase 2 Royal Tunnel Guard summon and Phase 3 Twentieth Bell Toll!).
- **Alchemical & Adventuring Belt:** Stocked at Kindling & Co. and Old Barnaby's Deep Cart:
  - **Alchemist's Fire** (8s): Ranged touch fire flask — sets foes ablaze and halts Cave Troll regrowth.
  - **Warming Draught** (7s): Restores +50 Heat and clears 1 Fatigue.
  - **Antitoxin** (6s): +3 Fortitude vs Venom/Paralysis for 1 hour and eases 1 Fatigue.
  - **Smoke Bomb** (8s): Guaranteed clean combat getaway.
  - **Thieves' Picks** (10s): Passive +2 bonus to Disable Device checks.
- **In-Combat Parley & Wild Empathy:** Intelligent foes accept Diplomacy, Bluff, Intimidate, or Bribe; **Frost-Striders (Rangers)** can also Parley with Beast foes via **Wild Empathy**!

## 3. Supernatural Powers & Exact Revised Fatigue

- **39 Unified True20 Powers (`powers.rs`):** Full Wizard, Cleric, Mind-Seer (Psion), Bell-Skald (Bard), Bell-Knight (Paladin), and Frost-Strider (Ranger) power suites.
- **Exact Cumulative Strain:** Every fatiguing power checks Will against `max(power_dc, 10 + ceil(level / 2)) + strain`. Strain increments by 1 on every fatiguing cast and clears **only** after **60 uninterrupted quiet minutes** or Adept's *The Talent*.

## 4. Persistent Hearthcross & Recurring Dungeon Characters

- **Town Threat & Safe Curfew:** Hearthcross starts at Town Threat 6. Exposing the Market Peddler, stopping Guild Alley muggers, rescuing Watchman Toren (Frozen Canal) and Sergeant Aldric's trapped patrol (Floor 6), and returning Stronghouse heirlooms reduce Town Threat. Reaching **Town Threat ≤ 2** (or Reputation ≥ +5) unlocks **Safe Curfew** — granting an additional Garrick shop discount and an **Express Lift Shortcut** straight back to town from any floor below Floor 10!
- **Perform Busking:** Play a song at the Lantern Inn or Market Square once per day for silver tips and Attitude shifts.
- **Recurring Dungeon Characters:** **Kestrel the Fox** (Acts I–III on Floors 3, 8, and 14, remembering whether you partnered or outwitted her), **Sergeant Aldric's Trapped Watch Patrol** (Floor 6), and **Old Barnaby's Deep Cart** (Floor 12), plus flooded cistern dives (`Swim`/`Jump`/`Craft`/`Survival`) and scared-child/sly-hunter vignettes.

## 5. Saves & Migration

Saves use schema **version 4** in `%APPDATA%\Godot\app_userdata\Twenty Below\heroes` with full `#[serde(default)]` backwards compatibility for all 1.0–2.5 saves.
