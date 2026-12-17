# Rules for a single delver

The game uses original encounters and a compact d20 simulation. It adapts selected rules from Green Ronin's [True20 Bestiary](https://greenroninstore.com/products/true20-bestiary-pdf), chapters 1–3, and True20 Adventure Roleplaying, Revised Edition, chapters 2, 6 and 8. No books, chapter text, commercial maps or external models are required to build the public game.

## Creature advancement

Chapter 1, Modifying Creatures, allows intelligent adversaries to gain heroic role levels. The trained variants here add Warrior combat progression to the base of a chosen creature. The starting level never drops below that profile. The final foe is a trained version of a small species. The code keeps the same size and Dexterity modifiers and adds nineteen Warrior levels. Its crown and armor identify the veteran.

| Game family | Starting level | Base combat | Basis for the variant |
| --- | ---: | ---: | --- |
| Kobold | 1 | 1 | Small Warrior, spear, Dodge |
| Goblin | 1 | 1 | Local goblinoid Warrior |
| Orc | 1 | 1 | Grey orc Warrior |
| Dwarf | 1 | 1 | Dwarf Warrior |
| Harpy | 7 | 7 | Monstrous humanoid, Revised chapter 8 |
| Cave troll | 6 | 4 | Giant humanoid, fire impedes recovery |
| Bugbear | 3 | 2 | Goblinoid humanoid |
| Double | 1 | 1 | Original mirror-born Warrior |
| Ghoul | 2 | 1 | Intelligent undead with added Warrior levels |
| Minotaur | 6 | 6 | Large monstrous humanoid |
| Ogre | 5 | 3 | Giant humanoid inspired by the ogre mage |
| Frost giant | 14 | 10 | Large cold giant |
| Vampire | 1 | 1 | Vampire template over a Warrior, keeping the host combat bonus |
| Cinder fiend | 8 | 8 | Local outsider based on the chain fiend |
| Ice dragon | 15 | 15 | Young adult dragon trained as a guardian |

The table describes advancement, not a promise of identical tabletop encounters. The engine uses a single defense, compressed weapon and Toughness progression, simplified gear, a scheduled special attack and a lethal injury track. It abstracts monster skills, feats, resistances and spell lists. Power costs, rescue, fatigue caps, instant recovery at the inn and shrine vows are solo game rules. The innate ability and extra Warrior layers are separate in the calculation in `engine/src/rules.rs`. Existing saved opponents keep their rolled state.

## Cold and travel

The temperature thresholds are strict. Below 40°F, 0°F and −20°F, the unprotected intervals are 60, 10 and 1 minutes. A winter coat changes those intervals to safe, 60 and 10. Extreme exposure also checks damage each minute. A coat converts it to a simplified bruise track. Three bruises cost a fatigue level. Difficulty begins at 15 and increases per check. A DC 15 Survival roll can add 2 while moving or 4 while waiting. Fortitude includes role, Ward and gear. Returning home, lighting the floor or drinking at a spring resets exposure.

A walking step normally spends ten minutes. A fighting action or a short crossing on black ice spends one. A separate heat reserve represents longer expeditions. Turning, reading and opening menus are free. The calendar has no hidden dice effect. Food and water count expedition actions. The bank pays at midnight. Rest grants supplies and recovery even when silver runs out.

## Progression and saves

Fighter and Wizard are the two launch paths. Each has its own combat action and exploration talent. Talents share a rolling fatigue cost with the special attack. A furnace offers a nonmagical alternative. The third vow in a discipline grants a persistent benefit. Each saved journey has a path identifier, vows, route knowledge, story decisions, exposure clock, random stream and pending choices. Legacy files retain their training totals. New choices record their order.

The engine accepts a revision before gameplay actions. An immediate duplicate returns the prior result and an older revision cannot spend again. Slot creation and replacement stay outside this protocol. The desktop client is local and trusted, with map geometry supplied for rendering and visible discoveries tracked separately.
