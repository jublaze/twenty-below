# The First Thaw

This is the design for the first playable expedition. The prototype should answer one question. After stepping through a teleporter with an injury and silver in hand, can the player recognize the way home and decide whether to risk another room?

## Walk the square

Start in the inn. Pick a Fighter or Wizard, name one adventurer and walk out with ordinary clothes, a dagger and no armor. A slate marker points north to the shrine, east to the bank, west to the shop and south to the stair. The inn opens on the northwest corner. Shortcuts to visited services save repeat walks.

Use a five-by-five town footprint. The hero starts at (1,1), the square is (2,2), the shrine (2,1), the bank (3,2), the shop (1,2) and the stair (2,3). Only those six squares are walkable. Coordinates count from zero at the northwest corner. The inn has two doors, one east and one south.

## Follow the bell rope

An original test pocket for the first floor. North is up. Letters stand for traversable squares, dots for plain floor and # for solid rock. Cardinal neighbors connect unless a gate is closed.

```text
#########
#S..J..F#
#.##.####
#G##K..B#
#.#####.#
#L..V..T#
#########
```

| Mark | Encounter |
| --- | --- |
| S | Stair. Arrive facing east. An iron chain descends through the floor beside the landing. |
| J | Junction. Ahead, running water. To the right, a bell rope stiff with frost. |
| F | Fountain. Inspect the sculpture or risk a drink. Record the observed effect. |
| K | One kobold. Swing the camera sideways. Return to first person after a win. Retreat uses the actual resolved destination. |
| B | Bell chamber. Claim the silver token. A furnace can warm the lower gallery. Both paths can use the hand crank and fuel. A Wizard with Fire Shaping can try to ignite the brazier. Failure leaves the crank usable. |
| T | One-way teleporter. Stepping onto it deposits the hero at L facing north. Do not reveal the intervening route. |
| L | Landing. The same iron chain runs up through the ceiling. Pull it here to unlock G permanently. |
| G | Grille. Visible from the stair side, operable from the landing. Returning through S always remains possible by the upper route before taking T. |
| V | Optional cache. The lower gallery is cold. Show the journey time, current protection and next exposure check before committing. |

A normal trip follows S → J → K → B → T → L → G → S. From L, the cache tempts the player east. Carry the token back to the shrine to demonstrate advancement, bank the silver and rest at the inn. A player can walk back from B without taking the teleporter. Leave the furnace optional. Use a test clock near the exposure boundary to demonstrate cold without distorting normal travel time.

## Watch the result

- **Orientation.** Both paths can get home with no power use. After teleportation, the player recognizes the landing by the chain or explores until they find the gate. The local map never draws a fictitious corridor between T and L.
- **Input.** Offer forward, back and quarter-turns on the keyboard, controller and touch pad. Hold forward through K. No repeated input may select the first combat option or accept loot.
- **Presentation.** Frame a small and a large opponent in a narrow passage. Keep side openings and both silhouettes legible. Skipping animation, using reduced motion and reopening the app must yield the same result.
- **Rules.** Reject unavailable actions without spending time or rolling. Resolve a valid activation and its costs exactly once. Try success, failure, a duplicate command and a reload at the pending decision.
- **Economy.** Repeat the visit to the bank and shrine. A deposit, a reward and a level grant must each be accounted for exactly once. Waiting in a menu cannot generate income.
- **Discovery.** Reload after the fountain, a combat round, the teleport and the gate opening. Preserve facing, elapsed time, discoveries, injuries, inventory, pending choices and random stream position.

## Keep iteration cheap

Check layout, IDs, exit links and route reachability as data. A content-only edit should need no native compilation. Exercise the camera from recorded turn results while the simulation is under development. After a rules edit run the relevant Rust tests with a warm cache. Rebuild the client bridge only when its inputs change. Run a complete platform export for integrated playtests or a packaging change, and record what it cost.
