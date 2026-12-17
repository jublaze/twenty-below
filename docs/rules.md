# Rules for a single delver

The game uses original encounters and a compact d20 simulation. It adapts selected rules from Green Ronin's [True20 Bestiary](https://greenroninstore.com/products/true20-bestiary-pdf), chapters 1–3, and True20 Adventure Roleplaying, Revised Edition, chapters 1–3, 5, 6 and 8. No books, chapter text, commercial maps or external models are required to build the public game.

## Building a human hero

The two paths adapt the Warrior and Adept. Every hero has six points, starting modifiers from 0 to +5 and a human bonus feat and skill. Dodge Focus adds one Defense. Wealthy adds four Wealth. Great Fortitude, Lightning Reflexes or Iron Will adds two to the named save. Known skills have level + 3 ranks. Four are assigned by path, one is the human choice and Intelligence fills the remaining entries. Survival improves cold checks, Search helps against glass stairs and Sense Motive can expose an ambusher. The remaining skills are on the sheet for role identity and future checks. They do not imply an action system for every skill.

The role tables supply combat, base saves and reputation. Conviction recovers to three plus one per two levels after first. Blessings may carry it higher. At levels 6, 12 and 18 a Fighter gains Strength, Constitution then Dexterity. A Wizard gains Intelligence, Wisdom then Constitution. Fixed paths, nonnegative starting scores, the four path features, solo attack and defense adjustments, and shrine vows instead of open feat purchases are game adaptations.

## Silver and risk

Wealth starts at 5 + Charisma, with the Wealthy bonus if chosen. Every fourth bell adds one Wealth and raises the daily stipend by one silver from its initial one. At each midnight the bank adds the stipend and pays interest calculated on the previous balance. Daily basis points equal 20 + 6 × Wealth + 9 × Charisma. At Wealth 5 and Charisma 0, that is 0.50 percent. Unpaid fractions carry between days. The two finest cloak tiers give +1 and +2 Charisma respectively.

Weapons, boots, rings, armor, shields and cloaks have four upgrades apiece. Each price uses the slot base cost times 1, 3, 7 or 15 plus two silver per four recovered bells. These silver, interest and equipment rules are specific to Twenty Below.

Patrol pressure rises in passages, at junctions and on cleared hunting and warden squares. Waiting at a stair also draws foes. An encounter can trigger after four pressure points and is certain by thirteen. Entering a fresh floor or starting a fight clears pressure. The shrine spends no hunt marks at level 1, then one at levels 2–7, two at 8–13 and three at 14–19. Each non-warden win earns one. The twenty keepsakes provide a one-time boon and either a gear upgrade or coin and Conviction.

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
| Crypt rat | 1 | 0 | Small dire rat variant, animal progression |
| Rime wolf | 2 | 1 | Wolf variant, animal progression |
| Bell skeleton | 1 | 0 | Skeleton variant, undead progression |
| Glass spider | 1 | 0 | Small spider variant, vermin progression |

The last four use three-quarter combat for animal and vermin types and half for the skeleton. These are original variants. Size, special moves, defenses and damage are tuned for a solo crawler.

The table describes advancement, not a promise of identical tabletop encounters. The engine uses a single defense, compressed weapon and Toughness progression, simplified gear, a scheduled special attack and a lethal injury track. It abstracts monster skills, feats, resistances and spell lists. Power costs, rescue, fatigue caps, instant recovery at the inn and shrine vows are solo game rules. The innate ability and extra Warrior layers are separate in the calculation in `engine/src/rules.rs`. Existing saved opponents keep their rolled state.

## Cold and travel

The temperature thresholds are strict. Below 40°F, 0°F and −20°F, the unprotected intervals are 60, 10 and 1 minutes. A winter coat changes those intervals to safe, 60 and 10. Extreme exposure also checks damage each minute. A coat converts it to a simplified bruise track. Three bruises cost a fatigue level. Difficulty begins at 15 and increases per check. A DC 15 Survival roll can add 2 while moving or 4 while waiting. Fortitude includes role, Ward and gear. Returning home, lighting the floor or drinking at a spring resets exposure.

A walking step normally spends ten minutes. A fighting action or a short crossing on black ice spends one. A separate heat reserve represents longer expeditions. Turning, reading and opening menus are free. The calendar has no hidden dice effect. Food and water count expedition actions. The bank pays at midnight. Rest grants supplies and recovery even when silver runs out.

## Progression and saves

Fighter and Wizard are the two launch paths. Each has its own combat action and exploration talent. Talents share a rolling fatigue cost with the special attack. A furnace offers a nonmagical alternative. The third vow in a discipline grants a persistent benefit. Each saved journey has a path identifier, vows, route knowledge, story decisions, exposure clock, random stream and pending choices. Legacy files retain their training totals and existing positions. Version 2 saves get role defaults, credit for a pending level and a before-1.1 backup when first loaded. Version 3 saves include the human choices, gear, interest remainder, roaming encounters and keepsakes. New choices record their order.

The engine accepts a revision before gameplay actions. An immediate duplicate returns the prior result and an older revision cannot spend again. Slot creation and replacement stay outside this protocol. The desktop client is local and trusted, with map geometry supplied for rendering and visible discoveries tracked separately.
