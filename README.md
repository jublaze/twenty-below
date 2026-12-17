# Twenty Below

*At the town well, the water runs uphill. Twenty floors below, something has started ringing the bell.*

Twenty Below is a single-player, turn-based fantasy dungeon crawl in preproduction. Choose a Fighter or Wizard, take a dagger and the clothes on your back, and discover how far you can get before you have to turn home.

**Current milestone · The First Thaw.** Prove one round trip from town to a frozen bell chamber and back. The [expedition brief](docs/first-thaw.md) includes the town, map, return routes and playtest checklist. The first playable build is still ahead.

## The descent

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

The intended architecture pairs a Rust simulation with a Godot client for Windows and Android. The first experiment will measure whether both targets can share the same turn results, camera sequence and save format economically.

Keep data and presentation changes quick to inspect. Check map links and sample encounters without building a client. Run focused simulation tests for rule changes, then play the affected scene. Reserve full exports for platform changes and integrated milestones.

The public repository tracks original project material. External sourcebooks, working art libraries and private data stay outside the tree.
