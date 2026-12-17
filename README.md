# Twenty Below

*At the town well, the water runs uphill. Twenty floors below, something has started ringing the bell.*

**Windows x64 · By My Beard and Battlements 1.2.** Choose a Fighter or Wizard. Descend into a single original dungeon, win back twenty bells, then ring them at the shrine in Hearthcross. The campaign is playable from character creation to the ending.

Meet the residents in Hearthcross. Look for brass notices, follow white lamps and watch the square change as the bells come home. The twenty floors have unique locks, optional stories and return routes. The [rules notes](docs/rules.md) explain creature advancement, cold and solo adaptations. Find the fourteen saints in stone niches. Look down a corridor to see the warden before the camera swings into a duel. The Personal build uses private 3D models for the residents, adventurers, enemies and saints. The Public build retains the jointed figures, painted residents and simpler adventurer and spring pieces. The painted dialogue portraits, carved arches, stained glass and score are in both builds.

Every new hero starts at zero on the ability screen. Spend six points, or choose a spread and adjust it. Pick a human feat, pick a trained skill and review the result. Rust previews the combat numbers and interest rate without touching a slot. Fighters start with a short sword, Wizards with an ash staff. Press I to inspect saves, ranks, powers, Wealth, bank rate and six equipment slots.

## The score

Hearthcross has a town theme. Every four floors bring a new piece for the Bellworks, Cisterns, Ward, Forge and Choir. The duel cue fades out when a fight ends and the previous piece resumes. The music and effects levels are separate. The game plays the included stereo Ogg files directly. To regenerate the music and effects, run `python packaging/score.py` with NumPy, SciPy and SoundFile installed.

## Play

Extract the entire Windows archive and open **Twenty Below.exe**. No build tools or internet connection are needed for a packaged game. The [player guide](packaging/Read%20me.txt) covers controls and save locations. Private working assets stay outside Git.

Start in the inn. Walk one step east to the shrine, turn right and take two steps south to the well. Press **E** and select floor one. From there, try three steps east, one right turn and two more steps. Watch the combat camera swing out. Retreat is always an option.

| Keys | Action |
| --- | --- |
| W / S, up / down, 8 / 2 | One step forward or back |
| A / D, left / right, 4 / 6 | Turn 90 degrees |
| E / Enter / Space / 5 | Use the current square (numbers choose menu items) |
| Tab / I / H | Map, character and rolls, bandage |
| 1–5 in combat | Strike, special, retreat, guard, rally. 7 also retreats |
| 3 / 9 at a lift | Down / up one stop. From town, descend to the deepest open stop |
| J / F / V / L | Discovery book, talent, wait, inspect |
| M / Esc or 0 | Change camera motion, pause or back |

Use the number row or keypad with Num Lock on. Click either side to turn, high to step, low to back up, or the middle to interact. Right-click goes back. On a controller use the D-pad and A. B goes back, X opens the map, Y opens the journal and Start pauses. Set your name with the keyboard. There are three local autosave slots. Run one instance at a time.

## Getting home

The stair at S goes up one floor. Most chains at L do too. Chains on multiples of five run straight to town. The return cord follows the same rule and costs a quarter of the silver in your purse. Rescue costs half and a day. Banked silver survives a fall and earns interest at midnight alongside a stipend. Wealth and Charisma raise the rate. Check the shop for gear and supplies. Return to the shrine with a bell to choose a vow. After the first vow, bring hunt marks too. Roaming foes can return on every floor. Wait at S to lure more. A coffer at V and a different keepsake at O on each floor reward exploration.

The air gets colder as you descend. Check the map for the next cold save and known hearth locations. Light a hearth with the crank or Fire Shaping. The same fatigue rules apply when using that power in combat. Learn the shape of the junctions and look for fountains, mirrors and the blue light.

## Build and check on Windows

Use a recent stable Rust toolchain, MSVC build tools and standard Godot 4.8. Put the Godot executable at `.tools\godot.exe`, on PATH as `godot`, or set `GODOT` to the executable path. Cache the locked crates once with `cargo fetch --locked --manifest-path engine/Cargo.toml`. Subsequent iterations run offline.

```powershell
.\Play.cmd
cargo test --locked --offline --manifest-path engine/Cargo.toml
.\Play.cmd --headless -- --smoke --standins
.\Play.cmd --headless -- --campaign --standins
.\Play.cmd -- --capture --standins
```

The smoke run plays through the Bellworks, reloads a pending decision, returns to town and takes a shrine vow. It sends synthetic keyboard, controller and mouse events through the Godot viewport. It checks the roster, town, combat reload, retreat, map, fountain and recall. The campaign run walks both paths to the ending using ordinary commands. The capture run records the opening camera moves, then fast-forwards the recovery trips and saves screenshots locally. Tests use separate save directories.

To stage and archive a portable Windows build, run the following from the repository root in PowerShell 7.

```powershell
.\packaging\Windows.ps1
.\packaging\Archive.ps1
```

The resulting `dist\Twenty-Below-1.2-Public-win64.zip` includes the launcher, Godot executable, scripts, Rust executable and third-party notices. Packaging uses an explicit file list. A local-art build is for private play only.

## Implementation and limits

Rust owns [floor layouts](engine/src/floors.txt), combat, discovery, progression, economy, the clock and versioned saves. Godot owns the camera, 3D presentation, controls and audio. The Windows client exchanges one command and one JSON reply per action with a persistent process. The bridge is synchronous. A stalled child can block the client. An eventual mobile port needs an in-process adapter. This build targets Windows only.

The Windows package is unsigned and uses house rules. The d20 resolver uses lethal Toughness thresholds, injuries, fatigue checks, special moves and simplified recovery. The five regions share a stone kit, with different architectural details and hazards. Purchased armor, cape, shield and weapon upgrades appear over the base costume. A costume alone gives no protection. The first load of a legacy hero preserves a pre-upgrade file next to the slot. Keep local saves backed up and run one instance at a time.

[The First Thaw](docs/first-thaw.md) records the original design sketch. The live game uses the floor data above.
