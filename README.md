# Twenty Below

*At the town well, the water runs uphill. Twenty floors below, something has started ringing the bell.*

Twenty Below is a single-player, turn-based fantasy dungeon crawl in preproduction. Choose a Fighter or Wizard, take a dagger and the clothes on your back, and discover how far you can get before you have to turn home.

## Play the Windows camera experiment

You can play a small, original section of the Bellworks. Find the silver bell and bring it back to the stair. Both paths can finish, and there are two ways home. Look for a chain and listen for the bell.

1. Install [Rust with Cargo](https://rustup.rs/) and any Windows build tools the installer requests. Use standard [Godot 4.8](https://godotengine.org/download/windows/).
2. Put the Godot executable at `.tools\godot.exe` in this checkout, put `godot` on PATH, or set the `GODOT` environment variable to the executable path.
3. Double-click **Play.cmd**. Cargo checks the small dependency-free simulation offline, then the launcher starts the scene directly. The public version uses geometric playing pieces.

| Keys | Action |
| --- | --- |
| X | Switch Fighter or Wizard before the first step |
| W / S or up / down | Walk forward or back one square |
| A / D or left / right | Turn a quarter circle |
| E or Enter | Interact with the current square |
| 1 / 2 / 3 | Strike, use your special move or retreat |
| M | Switch between smooth and instant camera motion |
| R / Esc | Restart the run or quit |

You can also click the action buttons. To see the camera move quickly, tap **W W W D W W**, allowing each move to finish. Try retreating, stepping back in and winning. Watch where the camera returns you.

This experiment starts at the dungeon stair. The drake encounter has scripted hits and no lethal damage. Drive and Fire Shaping currently test presentation. The [expedition brief](docs/first-thaw.md) describes the larger milestone, including the town, kobold encounter and survival rules. Saves, full character creation, controller support, mobile packaging and the other floors are future work.

## The planned descent

Travel in first person, one square at a time. Step forward, back up, or turn a quarter circle. In combat the camera swings out to show both combatants in profile in the same 3D space. When the encounter resolves, find your bearings from the same square and facing, unless the encounter itself moved you.

One original dungeon descends through twenty connected floors. Each region grows colder. Frost on the stone tells you when to prepare. A shuttered doorway, a working furnace or the sound of running water can change the route you choose home.

| Depth | Region | What to learn |
| --- | --- | --- |
| 1–4 | The Bellworks | Follow bell ropes, spot false walls and find the first shortcut. |
| 5–8 | The Cisterns | Read water levels and decide when to trust a fountain. |
| 9–12 | The Inverted Ward | Find your bearings after a teleporter drops you among familiar doorways. |
| 13–16 | The Quiet Forges | Trade time and resources for heat along the route back. |
| 17–20 | The Still Choir | Cross short stretches of extreme cold and bring the bell home. |

## The return

Walk the town square. Rest at the inn, bank silver, buy supplies at the shop and advance at the shrine. In the dungeon, keep an eye on injuries, fatigue and the distance to warmth. There are fewer wandering fights than fixed encounters. Look for the telltale marks of a dangerous veteran even among familiar creatures.

The map records discoveries. A player who recognizes a landmark after a teleport should have an advantage. Every required route has a solution for both starting paths.

## An old rhythm with room for surprises

A step takes one key. A turn fits on one line of text. If you know your way around a 1980s dungeon crawl, you should feel at home by the first junction. Look closely on the way back. A place you remember may bear the consequences of a choice you made further down.

Keep a reliable world with clues you can learn to read. Leave space for quiet, for curiosity and for the occasional terrible decision. Let players speed through familiar actions, inspect a roll or skip a camera sweep without losing a turn.

## Who you become

**Version 1.0 starts with Fighter and Wizard.** Pick a name and appearance, take a ready-made starting build if you like, then shape the adventurer through equipment, feats, skills and powers. Two Fighters should be able to disagree about the best way through a room.

Design recruitment and advancement to accept more role-paths later. A room should ask what the hero can do. Any path with the right ability should get the same opportunity at the same cost. New paths should preserve existing characters and give returning players reasons to revisit familiar places.

## Development

Rust owns turns, coordinates, heading, combat and discoveries. Godot owns input, geometry, camera and sound. Both read `client/bellworks.txt`. Godot starts one local Rust process and exchanges one command and one JSON response per action over standard I/O. No network services or native extension builds are required. A stalled child can block this development client. Android needs a separate in-process integration test before choosing a production bridge.

Run these checks in PowerShell from the repository root.

```powershell
cargo test --offline --locked --manifest-path engine/Cargo.toml
.\Play.cmd --headless -- --smoke --standins
.\Play.cmd -- --capture --standins
```

The smoke run checks both paths, retreat, the fountain, facing after combat, the teleporter, return home and a backwards approach. The capture run also plays the camera sweeps and writes local screenshots to `.local`. Both exit automatically.

Keep data and presentation changes quick to inspect. Check map links and sample encounters without building a client. Run focused simulation tests for rule changes, then play the affected scene. Reserve full exports for platform changes and integrated milestones.

The public repository tracks original project material. External sourcebooks, working art libraries and private data stay outside the tree.
