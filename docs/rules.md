# True20 Rules & Mechanics (Twenty Below 2.0)

Twenty Below 2.0 implements a transparent, solo-tuned simulation faithful to **True20 Adventure Roleplaying (Revised Edition)** and the **True20 Bestiary**, anchored to predetermined 20-level **Role-Paths** so builds are fast to start, tactically distinct, and impossible to brick.

## 1. Building a Hero: Paths, Backgrounds & Nature

Choose one of **6 Role-Paths** across the three True20 Roles:

| Path | Role | Combat | Strong Saves | Key Ability | Core Ability | Signature Progression |
| --- | --- | --- | --- | --- | --- | --- |
| **Fighter** | Warrior | Full (`level`) | Fort | STR / DEX | **Determination** | Power Attack, All-Out, Cleave, Great Cleave, Improved Critical, Weapon Mastery |
| **Defender** | Warrior | Full (`level`) | Fort | CON / STR | **Determination** | Heavy Armor, Defensive Attack, Counterattack, Indomitable, Draining Defense |
| **Wizard** | Adept | Half (`floor(l/2)`) | Will | INT | **The Talent** | Fire Shaping, Elemental Blast, Light Shaping, Mind Touch, Cure, Ward, Enhance Ability |
| **Cleric** | Adept | Half (`floor(l/2)`) | Will | WIS | **The Talent** | Cure, Ward, Truth-Reading, Sense Minds, Light Shaping, Calm, Enhance Ability |
| **Thief** | Expert | 3/4 (`floor(3l/4)`) | Ref + Will | DEX / CHA | **Expertise** | Stealth, Disable Device, Sneak Attack, Evasion, Canny Dodge, Diplomacy, Bluff |
| **Assassin** | Expert | 3/4 (`floor(3l/4)`) | Ref + Fort | DEX / INT | **Expertise** | Assessment, Feint, Demoralize, Sneak Attack, Death Strike, Poison/Crit precision |

- **Ability Points:** Distribute 6 ability points across STR, DEX, CON, INT, WIS, CHA (each starting 0 to +5, or use the path preset).
- **6 Backgrounds:** Human (bonus feat + bonus skill + extra Conviction cap), Haffin (Small: +1 atk/Def, +4 Stealth, lucky saves), Dvegar (+1 CON, Darkvision, cold/poison grit), Alfar (+1 DEX, Keen Senses, Will poise), Gnodar (Small: +1 INT, craft/arcane knack), Orig'kar (+1 STR, Intimidate, hardy build).
- **Nature (Virtue & Vice):** Choose 1 of 7 Virtues and 1 of 7 Vices. Upholding your Virtue or leaning into your Vice in Hearthcross and dungeon scenes awards Conviction (capped per day).
- **Skills:** Trained skills equal `level + 3 + ability + gear/background`. All 20 skills are wired to live checks (Diplomacy, Bluff, Intimidate, Gather Information, Sense Motive, Stealth, Search, Notice, Disable Device, Survival, Medicine, Climb, Swim, Acrobatics, Concentration, Knowledge, Sleight of Hand, Craft, Escape Artist, Ride/Handle).

## 2. Combat, Damage Tracks & Maneuvers

- **Encounters:** 1 to 3 foes at once (roaming patrols, wardens, or Hearthcross alley muggers).
- **Two-Track True20 Damage:**
  - **Lethal Track:** Bruised (-1 cumulative Toughness penalty) → Hurt → Wounded (Disabled) → Dying → Dead.
  - **Nonlethal Track:** Bruised (NL) → Dazed → Staggered → Unconscious.
  - **Stunned** state (from heavy blows or special traits) strips defense bonuses and forces recovery.
- **Critical Hits:** Rolling within weapon threat range (20, or 19–20 with Improved Critical) triggers a **Confirmation Roll** against target Defense; confirmed crits add **+5** to Toughness save DC.
- **Tradeoffs & Maneuvers:**
  - *Power Attack* (-atk / +dmg up to +5), *Accurate Attack* (+atk / -dmg), *All-Out Attack* (+atk / -Def), *Defensive Attack* (-atk / +Def), *Guard* (+4 Def & +2 Toughness).
  - *Feint* (Bluff vs Sense Motive → target flat-footed), *Demoralize* (Intimidate vs Will → target shaken), *Assessment* (Sense Motive vs Bluff → reveal target stats & +2 tactical bonus), *Trip* (opposing check → prone).
- **In-Combat Parley:** Intelligent foes (humanoids, urban muggers, intelligent wardens) can be parleyed mid-fight via Diplomacy, Intimidate, Bluff, or Bribe.

## 3. Supernatural Powers & Exact Revised Fatigue

- **Unified Power Engine (`powers.rs`):** 13 True20 powers (Fire Shaping, Elemental Blast, Light Shaping, Cure, Ward, Mind Touch, Truth-Reading, Sense Minds, Calm, Enhance Ability, Heart Reading, Move Object, Elemental Weapon) usable in combat and in the field (`Powers` menu or `F`).
- **Exact Cumulative Strain:** Every fatiguing power checks Fortitude (or Concentration/Will where applicable) against `max(power_dc, 10 + ceil(level / 2)) + strain`. Each fatiguing use increments `strain` by 1.
- **60-Minute Reset Rule:** Cumulative `strain` resets to `0` **only** after **60 uninterrupted minutes** without casting a fatiguing power (or immediately via Adept's *The Talent*).

## 4. Dual Conviction System

Conviction refreshes to `3 + floor((level - 1) / 2)` (plus Background/Shrine bonuses) on full rest and can be earned through Nature play, keepsakes, and shrine vows:
1. **Improved Roll (Core True20):** Flag your next d20 roll so any result 1–10 becomes **11–20** (`d20 + 10` on 1–10).
2. **Post-Result Rewind (Trungeon):** Rewind the immediately preceding unfavorable turn (preserving silver/item costs and keeping the advanced RNG stream so you cannot farm the same seed).
3. **Role Core Abilities:** *Determination* (shrug off Stunned/Wounded/Fatigued), *The Talent* (clear casting strain & empower next power), *Expertise* (auto-surge a skill/maneuver check).
4. **Extra Effort & Instant Recovery:** Push through fatigue or immediately clear one step of fatigue/hurt.

## 5. Two-Dungeon Model: Hearthcross & The Twenty Floors

- **Hearthcross (13×11 Social Dungeon):** Features the Lantern Inn (Hugh), Shrine of the Thaw (Elin), Kindling & Co. (Garrick), Counting Vault (Maren), Wellhead Lift (Pip/rope), Market Square (Hal & the 20-bell chandelier), Town Watchpost (Captain Bram), Bell-Ringer's Row, Frozen Canal, Guild Alley (Vex), and the Collector's Stronghouse. Each of the 8 residents tracks a persistent True20 Attitude (*Hostile → Unfriendly → Indifferent → Friendly → Helpful*), unlocking Diplomacy shop discounts (up to 15%), next-floor Gather Information intel, curfew relief, and Stronghouse access. Walking unlit districts after curfew risks urban encounters (Alley Cutpurse, Canal Footpad, Curfew Watchman, Bell Cultist).
- **Dungeon Vignettes:** Below the well, multi-dimensional non-combat encounters (scared child, sly treasure hunter, wounded delver, sunken vault niche) reward Empathy, Diplomacy, Medicine, Disable Device, and Search alongside combat.
- **23 Bestiary Species:** 19 dungeon families plus 4 urban foes, culminating in the legal Lv 20 Warrior-advanced **The Last Kobold** wearing its golden bell-crown.

## 6. Saves & Migration

Saves use schema **version 4** in `%APPDATA%\Godot\app_userdata\Twenty Below\heroes`. Loading any legacy v1, v2, or v3 hero automatically creates a `.before-2.0.json` archive beside the slot and migrates the hero cleanly into 2.0 Hearthcross.
