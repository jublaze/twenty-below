# Twenty Below

*At the town well, the water runs uphill. Twenty floors below, something has started ringing the bell.*

**Windows x64 · Bells & Cobblestones 2.0.** A True20 Revised Edition dungeon crawler and social town adventure. Choose one of **six predetermined True20 Role-Paths** (Fighter, Defender, Wizard, Cleric, Thief, or Assassin), pick one of **six Backgrounds** (Human, Haffin, Dvegar, Alfar, Gnodar, Orig'kar) and a **Virtue / Vice Nature**, explore the expanded 13×11 social town of **Hearthcross**, and descend twenty frozen floors to recover the twenty bells.

## What's new in 2.0

- **Six True20 Role-Paths:** Anchored to predetermined 20-level feat, skill, and power progressions across Warrior (`Fighter`, `Defender`), Adept (`Wizard`, `Cleric`), and Expert (`Thief`, `Assassin`), with authentic Role Core Abilities (**Determination**, **The Talent**, **Expertise**) and 6 Backgrounds.
- **Authentic True20 Combat & Powers:** Multi-foe encounters (1–3 foes), tactical tradeoffs (Power Attack, Defensive Attack, All-Out Attack, Accurate Attack), maneuvers (Feint, Demoralize, Assessment, Trip), Critical Threat & Confirmation, dual Lethal + Nonlethal damage tracks, Sneak Attack, Cleave, Defender counterattacks, 13 unified Supernatural Powers, and exact Revised Edition cumulative Fatigue (resetting only after 60 uninterrupted quiet minutes or *The Talent*).
- **Dual Conviction System:** Spend Conviction for **Core True20 Improved Roll** (d20 floor 11), **Role Core Abilities**, **Extra Effort**, **Instant Recovery**, or **Post-Result Rewind** (rewinding the last unfavorable turn while keeping the dice stream moving forward).
- **Two-Dungeon Architecture:** Hearthcross is now a connected 13×11 **Social Dungeon** with persistent Resident Attitudes (Hostile → Helpful), Diplomacy discounts, Gather Information intel, Market Square, Town Watchpost, Bell-Ringer's Row, Frozen Canal, Guild Alley, nighttime alley muggings, and an optional Stronghouse raid. Below the well, multi-dimensional dungeon vignettes (lost child, sly treasure hunter, wounded delver, sunken vault) and in-combat **Parley** let social and stealth builds shine alongside warriors and casters.
- **2.0 Visuals, UX & Art:** Dynamic **Thawing Hearthcross** sky and fog that warm with every bell returned, biome particle motes, live **Die-Roll Ticker**, Roll Ledger, Bestiary Codex, Town Attitudes ledger, Field Powers drawer, and 10 new 2K PBR Meshy 3D landmarks and rigged characters in the Personal build (while Public builds keep clean procedural fallbacks and 0 private binaries).

## Play

Extract the entire Windows archive and open **Twenty Below.exe**. No build tools or internet connection are needed for a packaged game. The [player guide](packaging/Read%20me.txt) covers controls and save locations, and [docs/rules.md](docs/rules.md) documents the True20 mechanics. Private working assets stay outside Git.

| Keys | Action |
| --- | --- |
| W / S, up / down, 8 / 2 | One step forward or back |
| A / D, left / right, 4 / 6 | Turn 90 degrees |
| E / Enter / Space / 5 | Use the current square (numbers choose menu items) |
| Tab / I / H | Interactive map, Hero Sheet / Rolls / Codex / Town / Powers, bandage |
| 1–6 in combat | Strike, Power/Special, Maneuvers, Guard/Tradeoff, Conviction, Parley (7 retreats, 8 rewinds) |
| 3 / 9 at a lift | Down / up one stop. From town, descend to the deepest open stop |
| J / F / V / L | Discovery book, Field Power / Talent, wait, inspect |
| M / Esc or 0 | Change camera motion, pause or back |

## Build and check on Windows

Use a recent stable Rust toolchain, MSVC build tools and standard Godot 4.8. Put the Godot executable at `.tools\godot.exe`, on PATH as `godot`, or set `GODOT` to the executable path. Cache the locked crates once with `cargo fetch --locked --manifest-path engine/Cargo.toml`. Subsequent iterations run offline.

```powershell
.\Play.cmd
cargo test --locked --offline --manifest-path engine/Cargo.toml
.\Play.cmd --headless -- --smoke --standins
.\Play.cmd --headless -- --campaign --standins
.\Play.cmd -- --capture
```

To stage and archive a portable Windows build in PowerShell 7:

```powershell
.\packaging\Windows.ps1
.\packaging\Archive.ps1
```

Pass `-LocalArt` to `packaging\Windows.ps1` for a local-only Personal edition with private `.glb` models.

## Architecture

Rust (`engine/src/`) owns [floor layouts](engine/src/floors.txt), True20 role-paths (`paths.rs`), combat & maneuvers (`combat.rs`), unified supernatural powers & fatigue (`powers.rs`), town & dungeon social encounters (`social.rs`), bestiary & damage tracks (`rules.rs`), economy, the clock, and versioned saves (v4 with automatic v1/v2/v3 migration and `.before-2.0.json` backups). Godot (`client/`) owns the 3D presentation, camera, UI, and audio over a strict stdin/stdout JSON bridge ready for a future Android adapter.
