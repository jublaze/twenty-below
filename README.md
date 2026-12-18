# Twenty Below

*At the town well, the water runs uphill. Twenty floors below, something has started ringing the bell.*

**Windows x64 · Twenty Below 3.0 (Complete True20 Edition).** A True20 Revised Edition & Fantasy Paths dungeon crawler and social town adventure. Choose from **11 True20 Role-Paths**, **6 Backgrounds**, and **14 Nature Traits**, explore the persistent 13×11 social town of **Hearthcross**, navigate recurring dungeon storylines, face multi-phase Wardens, and recover all twenty bells.

## What's new in 3.0

- **11 Kosher True20 Role-Paths (Official Fantasy Paths + Multiclass Hybrids):**
  - **Martial & Hybrid Warriors:** `Fighter`, `Defender`, **`Frost-Reaver`** (Barbarian — Rage, Improved Speed, Endurance, Great Cleave), **`Bell-Knight`** (Paladin Warrior 17/Adept 3 — Smite Opponent, Cure, Supernatural Weapon, Ghost Touch, Lucky), **`Frost-Strider`** (Ranger Warrior 17/Adept 3 — Longbow precision, Track, Wild Empathy beast parley, Familiar, Trailblazer, Ranged Pin).
  - **Supernatural Adepts:** `Wizard`, `Cleric`, **`Mind-Seer`** (Psion Adept 20 — Canny Dodge, Sense Minds, Psychic Shield/Weapon, Widened AoE Psychic Blast, Bliss, Sleep, Pain, Dominate, Severance).
  - **Experts & Skald:** `Thief`, `Assassin`, **`Bell-Skald`** (Bard Expert 14/Adept 6 — Perform skill, Inspire battle songs, Fascinate, Heart Reading/Shaping, Suggestion, Object Reading, Scrying, AoE Mass Suggestion).
  - **Curated Milestone Forks:** At Levels 5, 10, and 15, the Shrine offers a kosher True20 branching choice while keeping official defaults one click away.
- **Deeper True20 Combat, Packs & Boss Phases:**
  - **Multi-Foe Targeting & AoE:** Switch targets freely with `Tab` or `Target ›` (with a glowing golden target ring), and blast entire packs with AoE `Fire Shaping`, `Cold Shaping`, `Psychic Blast`, and `Mass Suggestion`.
  - **Visible Initiative & Surprise Rounds:** Notice/Sense Motive & Initiative rolls open every duel with crisp **SURPRISE ROUND! / AMBUSHED!** banners.
  - **Multi-Phase Milestone Wardens:** Floors 5, 10, 15, and 20 (The Last Kobold's Phase 2 Royal Tunnel Guard Summon & Phase 3 Twentieth Bell Toll!) shift phases as they take wounds.
  - **True20 Alchemical & Adventuring Belt:** Stock and deploy **Alchemist's Fire** (halts Troll regrowth), **Antitoxin**, **Warming Draught**, **Thieves' Picks** (+2 Disable Device), and **Smoke Bombs** (guaranteed getaway).
- **Persistent Hearthcross & Recurring Dungeon Characters:**
  - **Town Threat & Safe Curfew Loop:** Stopping muggings, exposing the Sly Peddler, rescuing Watchman Toren / Sergeant Aldric's trapped patrol, and returning Stronghouse heirlooms lower Town Threat, unlocking **Safe Curfew** discounts at Garrick's Forge and an **Express Lift Shortcut** below Floor 10.
  - **Recurring Storylines & 21 Live Skills:** Meet **Kestrel the Fox** across Floors 3, 8, and 14, rescue the **Trapped Watch Patrol** on Floor 6, trade with **Old Barnaby** on Floor 12, busk with `Perform` in Hearthcross, and dive flooded cisterns (`Swim`, `Jump`, `Climb`, `Craft`, `Survival`).
  - **Algorithmic True20 Utility Audit:** Programmatically verified across all 21 skills, 39 powers, and every feat — published in [docs/true20_utility_audit.md](docs/true20_utility_audit.md), including an honest list of tabletop abilities that do not shine in a solo winter crawl.
- **Consistent 4-Head 3D Cast, Sculpted Props & UX Polish:**
  - **80 Bespoke 3D Assets (Personal Build):** 11 cohesive 4-head playable heroes with bespoke sculpted weapons (`weapon_axe`, `weapon_bow`, `weapon_lute`, `weapon_orb`, plus sword/staff/mace/dagger/shield), upgraded 4-head Hearthcross NPCs (Maren, Ruth, dedicated Widow Martha), and 100% sculpted dungeon props (`prop_mirror`, `prop_riddle_altar`, `prop_pedestal`, `prop_notice_board`, `prop_iron_grille`).
  - **Victory (`111_Victory`) & Exhausted (`114_Exhausted`)** animations, toggleable **Corner Minimap** (`N`), clickable **Last-Roll Modifier Breakdown**, **Ironbell Mode** challenge toggle, and Dawn **Turn-Par Medals** (`Gold Bell-Runner`, `Silver Watch-Bearer`, `Bronze Thaw-Bringer`).

## Play

Extract the entire Windows archive and open **Twenty Below.exe**. No build tools or internet connection are needed for a packaged game. See [packaging/Read me.txt](packaging/Read%20me.txt), [docs/rules.md](docs/rules.md), and [docs/true20_utility_audit.md](docs/true20_utility_audit.md).

## Build and check on Windows

```powershell
.\Play.cmd
cargo test --locked --offline --manifest-path engine/Cargo.toml
.\Play.cmd --headless -- --smoke --standins
.\Play.cmd --headless -- --soak --standins
.\Play.cmd --headless -- --campaign --standins
.\Play.cmd -- --capture
```

Stage a portable Windows x64 build in PowerShell 7:

```powershell
.\packaging\Windows.ps1            # Public edition
.\packaging\Windows.ps1 -LocalArt  # Personal edition (local-only .private models)
.\packaging\Archive.ps1 -LocalArt
```

## Architecture

Rust (`engine/src/`) owns [floor layouts](engine/src/floors.txt), 11 True20 role-paths & algorithmic utility audit (`paths.rs`), combat/AoE/boss phases/consumables (`combat.rs`), 39 supernatural powers & Revised fatigue (`powers.rs`), Hearthcross & recurring dungeon scenes (`social.rs`), bestiary & damage tracks (`rules.rs`), economy, the clock, and versioned saves (v4). Godot (`client/`) owns the 3D presentation, camera, UI, minimap, and procedural audio over a strict stdin/stdout JSON bridge ready for a future Android port.
