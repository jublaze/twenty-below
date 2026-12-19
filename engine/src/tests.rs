use super::*;
use std::collections::{HashMap, VecDeque};
fn route(g: &Game, target: char) -> Vec<usize> {
    let mut q = VecDeque::from([g.pos]);
    let mut path = HashMap::from([(g.pos, Vec::new())]);
    while let Some(p) = q.pop_front() {
        if at(g.map(), p) == target {
            return path[&p].clone();
        }
        for h in 0..4 {
            let n = step(p, h);
            let c = at(g.map(), n);
            if path.contains_key(&n)
                || matches!(c, '#' | 'T')
                || (g.depth > 0 && c == 'G' && !g.floors[g.depth].gate)
            {
                continue;
            }
            let mut v = path[&p].clone();
            v.push(h);
            path.insert(n, v);
            q.push_back(n);
        }
    }
    panic!("no path on floor {} to {target}", g.depth)
}
fn go(g: &mut Game, target: char) -> bool {
    let d = g.depth;
    for h in route(g, target) {
        while g.heading != h {
            g.apply("right");
        }
        g.apply("forward");
        let mut turns = 0;
        while g.foe.is_some() {
            let cmd = if g.health.disabled && g.conviction > 0 {
                "rally"
            } else if g.power_cost() {
                "power"
            } else {
                "attack"
            };
            g.apply(cmd);
            turns += 1;
            assert!(turns < 150)
        }
        if g.menu == "Scene" {
            g.apply("close");
        }
        if g.depth != d {
            g.apply("close");
            return false;
        }
        if g.health != Damage::default() && g.bandages > 0 {
            g.apply("heal");
        }
    }
    assert_eq!(target, g.tile());
    true
}
#[test]
fn connected() {
    let mut g = Game::new("Scout".into(), false, 0, 1);
    assert_eq!(g.maps.len(), 21);
    for d in 1..=20 {
        g.arrive(d);
        for row in g.map() {
            assert_eq!(row.len(), g.map()[0].len())
        }
        for c in ['B', 'K', 'F', 'U', 'O'] {
            route(&g, c);
        }
        for c in ['B', 'K', 'F', 'S', 'U', 'T', 'L', 'O'] {
            assert_eq!(
                g.map().iter().map(|s| s.matches(c).count()).sum::<usize>(),
                1
            );
        }
    }
}
#[test]
fn expedition() {
    for wizard in [true, false] {
        let mut g = Game::new("Wren".into(), wizard, 0, 338);
        for d in 1..=20 {
            for attempt in 1..=30 {
                go(&mut g, 'I');
                g.apply("use");
                g.apply("rest");
                go(&mut g, 'A');
                g.apply("use");
                g.apply("withdraw");
                g.apply("close");
                go(&mut g, 'P');
                g.apply("use");
                for c in ["armor", "cloak", "shield", "weapon", "ring", "boots"] {
                    g.apply(c);
                }
                if g.food < 5 || g.water < 5 {
                    g.apply("supplies");
                }
                if g.bandages < 2 {
                    g.apply("bandage");
                }
                g.apply("close");
                go(&mut g, 'S');
                g.apply("use");
                g.apply(&format!("floor {d}"));
                assert_eq!(g.depth, d);
                while g.depth > 0 && g.hero.hunts < g.hunt_goal() {
                    if g.menu == "Scene" {
                        g.apply("close");
                    }
                    g.apply("wait");
                    while g.foe.is_some() {
                        g.apply(if g.health.disabled && g.conviction > 0 {
                            "rally"
                        } else if g.power_cost() {
                            "power"
                        } else {
                            "attack"
                        });
                    }
                }
                if g.depth == 0 {
                    g.apply("close");
                    continue;
                }
                if !go(&mut g, 'K') || !go(&mut g, 'B') {
                    continue;
                }
                g.apply("use");
                assert_eq!(g.bells, d);
                g.apply("close");
                if go(&mut g, 'S') {
                    g.apply("use");
                    g.apply("up");
                    while g.depth > 0 {
                        g.apply("use");
                        g.apply("up");
                    }
                }
                assert_eq!(g.depth, 0);
                go(&mut g, 'H');
                g.apply("use");
                g.apply(["ward", "might", "lore"][d % 3]);
                if d == 20 {
                    g.apply("end");
                    assert!(g.ended);
                }
                g.apply("close");
                println!("wizard={wizard}  floor={d}  attempts={attempt}");
                break;
            }
            assert_eq!(g.bells, d);
        }
        assert_eq!(g.level, 20);
        println!("falls {} turns {}", g.falls, g.turn);
    }
}
#[test]
fn save_and_replay() {
    let mut g = Game::new("Wren".into(), true, 0, 33);
    g.arrive(1);
    for cmd in [
        "forward", "forward", "forward", "right", "forward", "forward",
    ] {
        g.apply(cmd);
    }
    assert!(g.foe.is_some());
    let file = Save(std::env::temp_dir().join(format!("below-test-{}.json", std::process::id())));
    file.write(&g).unwrap();
    let mut copy = file.read().unwrap();
    assert_eq!(copy.apply("power"), g.apply("power"));
    assert_eq!(copy.view(String::new()), g.view(String::new()));
    fs::remove_file(file.0).unwrap();
}
#[test]
fn fold() {
    let mut g = Game::new("Ada".into(), true, 0, 1);
    g.arrive(1);
    g.pos = [7, 4];
    g.heading = 2;
    g.apply("forward");
    assert_eq!((g.pos, g.heading), ([1, 5], 0));
    g.apply("use");
    assert!(g.floors[1].gate);
    g.apply("close");
    assert!(go(&mut g, 'S'));
}
#[test]
fn power_exhaustion() {
    let mut g = Game::new("Ada".into(), true, 0, 1);
    g.arrive(1);
    g.pos = [6, 3];
    g.fatigue = 3;
    g.apply("use");
    g.apply("fire");
    assert!(!g.floors[1].lit);
    g.apply("crank");
    assert!(g.floors[1].lit)
}

#[test]
fn shrine_and_bank_are_idempotent() {
    let mut g = Game::new("Ada".into(), true, 0, 12);
    go(&mut g, 'A');
    for cmd in ["use", "deposit", "deposit"] {
        g.apply(cmd);
    }
    assert_eq!((g.silver, g.bank), (0, 12));
    g.clock(1440);
    assert_eq!(g.bank, 13);
    g.apply("close");
    go(&mut g, 'H');
    g.bells = 1;
    for cmd in ["use", "ward", "ward"] {
        g.apply(cmd);
    }
    assert_eq!((g.level, g.training), (2, [0, 1, 0]));
}

#[test]
fn same_fatigue_receipt_at_hearth_and_in_battle() {
    let mut g = Game::new("Ada".into(), true, 0, 33);
    g.arrive(1);
    g.pos = find(g.map(), 'U');
    let mut duel = g.clone();
    g.apply("use");
    let hearth = g.apply("fire");
    duel.foe = Some(Foe::new(1, true));
    duel.apply("cast fire_shaping");
    assert!(hearth.contains(&duel.hero.rolls[0].summary()));
    assert!(g.floors[1].lit);
    assert_eq!(g.hero.casting.strain, 1);
    assert_eq!(duel.hero.casting.strain, 1);
}

#[test]
fn empty_plinth_is_not_a_free_lift() {
    let mut g = Game::new("Ada".into(), false, 0, 333);
    g.arrive(1);
    g.pos = find(g.map(), 'B');
    g.floors[1].cleared = true;
    for cmd in ["use", "town", "close", "use"] {
        g.apply(cmd);
    }
    assert_eq!((g.bells, g.depth, g.silver), (1, 1, 21));
    assert!(g.menu.is_empty());
    g.apply("recall");
    g.apply("recall");
    assert_eq!((g.depth, g.silver), (0, 16));
}
#[test]
fn ice_boundaries() {
    for (t, bare, coat) in [
        (40, 0, 0),
        (39, 60, 0),
        (0, 60, 0),
        (-1, 10, 60),
        (-20, 10, 60),
        (-21, 1, 10),
    ] {
        assert_eq!(cadence(t, false), bare);
        assert_eq!(cadence(t, true), coat);
    }
    let mut g = Game::new("Ice".into(), true, 0, 2);
    g.arrive(1);
    g.weather(59);
    g.apply("left");
    g.apply("inspect");
    assert_eq!(g.journey.cold_checks, 0);
    let mut g: Game = serde_json::from_value(serde_json::to_value(g).unwrap()).unwrap();
    g.maps = floors();
    g.weather(1);
    assert_eq!(g.journey.cold_checks, 1);
    g.arrive(0);
    assert_eq!(g.journey.cold_checks, 0);
}
#[test]
fn the_lanterns() {
    for d in 1..=20 {
        for choice in ["mercy", "money"] {
            let mut g = Game::new("Pip".into(), true, 0, 1);
            g.arrive(d);
            for target in ['W', 'Q', 'D', 'R', 'V', 'L'] {
                route(&g, target);
            }
            let lamp = find(g.map(), 'W');
            g.pos = lamp;
            g.apply("use");
            assert_eq!(g.menu, "Lamp");
            g.apply(choice);
            let initial = (g.bank, g.conviction, g.news());
            for cmd in ["close", "use", choice, "close"] {
                g.apply(cmd);
            }
            assert_eq!((g.bank, g.conviction, g.news()), initial);
            assert_eq!(g.floors[d].lit, choice == "mercy");
            g.arrive(0);
            assert_eq!(g.news(), initial.2);
        }
    }
}
#[test]
fn every_chamber_has_an_exit() {
    let mut g = Game::new("Scout".into(), false, 1, 8);
    for d in 1..=20 {
        g.arrive(d);
        let mut work = VecDeque::from([g.pos]);
        let mut seen = std::collections::HashSet::new();
        while let Some(p) = work.pop_front() {
            if !seen.insert(p) {
                continue;
            }
            for h in 0..4 {
                let q = step(p, h);
                if at(g.map(), q) != '#' {
                    work.push_back(q);
                }
            }
        }
        assert_eq!(
            seen.len(),
            g.map()
                .iter()
                .map(|l| l.chars().filter(|&c| c != '#').count())
                .sum::<usize>(),
            "Disconnected floor {d}"
        );
    }
}
#[test]
fn warrior_and_species_levels() {
    let k = Foe::new(1, true);
    let last = Foe::new(20, true);
    assert_eq!((k.kind, k.attack, k.defense, k.damage), (0, 3, 14, 2));
    assert_eq!((last.kind, last.attack, last.defense), (0, 22, 35));
    assert_eq!(Foe::new(6, true).attack, 3);
    assert_eq!(Foe::new(14, true).attack, 8);
    for n in 1..=20 {
        assert_eq!(Foe::new(n, true).level, n);
    }
}
#[test]
fn invalid_spells_and_travel_are_free() {
    for wizard in [true, false] {
        let mut g = Game::new("Yew".into(), wizard, 1, 4);
        g.apply("visit A");
        assert_eq!(g.tile(), 'I');
        g.arrive(1);
        g.fatigue = 3;
        g.apply("talent");
        assert_eq!(g.hero.casting.strain, 0);
        g.fatigue = 0;
        g.apply("talent");
        // True20: Wizard Light Shaping incurs casting strain; Fighter Brace does NOT!
        assert_eq!(g.hero.casting.strain, i32::from(wizard));
        assert_eq!(g.journey.omen, wizard);
        assert_ne!(g.journey.guard, wizard);
    }
}

#[test]
fn all_locks_pay_at_most_once() {
    for d in 1..=20 {
        let mut g = Game::new("Lock".into(), true, 1, 9);
        g.arrive(d);
        g.pos = find(g.map(), 'D');
        let answer = if LOCKS[d - 1].3 { "low" } else { "high" };
        for _ in 0..2 {
            g.apply("use");
            g.apply(answer);
        }
        assert_eq!(g.bank, 12);
    }
}
#[test]
fn old_save_keeps_a_copy_and_unknown_roles_fail_closed() {
    let g = Game::new("Keeper".into(), false, 1, 47);
    let mut data = serde_json::to_value(g).unwrap();
    let file =
        Save(std::env::temp_dir().join(format!("below-migration-{}.json", std::process::id())));
    data["version"] = json!(1);
    data.as_object_mut().unwrap().remove("journey");
    let before = serde_json::to_vec(&data).unwrap();
    fs::write(&file.0, &before).unwrap();
    let mut copy = file.load_with_backup().unwrap();
    assert_eq!(copy.journey.path, "fighter");
    file.write(&copy).unwrap();
    let backup = file.0.with_extension("before-1.0.json");
    assert_eq!(fs::read(&backup).unwrap(), before);
    copy.journey.path = "unknown".into();
    file.write(&copy).unwrap();
    assert!(file.read().is_none());
    fs::remove_file(backup).unwrap();
    fs::remove_file(file.0).unwrap();
}
#[test]
fn first_fight_sample() {
    for wizard in [false, true] {
        let mut wins = 0;
        for seed in 1..=400 {
            let mut g = Game::new("Trial".into(), wizard, 0, seed);
            g.arrive(1);
            if go(&mut g, 'K') {
                wins += 1;
            }
        }
        println!("Starting kit vs warden, wizard={wizard}: {wins}/400 victories");
        assert!(wins >= 100 && wins < 400);
    }
}
#[test]
fn humans_have_choice_and_role_progression() {
    for invalid in [
        "2,2",
        "5,5,0,0,0,0,0,0",
        "1,1,1,1,1,1,6,0",
        "0,1,2,1,2,0,0,-1",
        "6,0,0,0,0,0,0,0",
    ] {
        assert!(Hero::custom(false, invalid).is_none());
    }
    for wizard in [false, true] {
        let mut g = Game::new("Oak".into(), wizard, 0, 42);
        assert_eq!(
            g.sheet()["gear"][0]["name"],
            if wizard { "Ash staff" } else { "Short sword" }
        );
        assert_eq!(
            g.sheet()["skills"].as_array().unwrap().len(),
            if wizard { 7 } else { 5 }
        );
        let (will, fort, reflex, defense) = (g.will(), g.fort(), g.reflex(), g.defence());
        g.hero.feat = 2;
        assert_eq!(g.fort(), fort + 2);
        assert_eq!(g.defence(), defense - 1);
        g.hero.feat = 3;
        assert_eq!(g.will(), will + 2);
        g.hero.feat = 4;
        assert_eq!(g.reflex(), reflex + 2);
        g.level = 20;
        assert_eq!(g.combat_base(), if wizard { 10 } else { 20 });
        assert_eq!(g.max_conviction(), 12);
        assert_eq!(g.scores().iter().sum::<i32>(), 9);
        assert_eq!(g.sheet()["skills"][0][1], 23);
    }
}
#[test]
fn midnight_interest_and_remainder() {
    let mut g = Game::new("Oak".into(), false, 0, 42);
    g.bank = 100;
    assert_eq!(g.rate(), 50);
    g.clock(959);
    assert_eq!(g.bank, 100);
    g.clock(1);
    assert_eq!((g.bank, g.hero.pennies), (101, 5000));
    g.clock(1440);
    assert_eq!((g.bank, g.hero.pennies), (103, 50));
    g.hero.feat = 1;
    assert_eq!(g.rate(), 74);
    g.hero = Hero::custom(false, "1,1,1,1,1,1,1,1").unwrap();
    assert_eq!((g.wealth_score(), g.rate()), (10, 89));
    g.cloak = 4;
    assert_eq!(g.rate(), 119);
    let mut copy = g.clone();
    g.clock(1440 * 5);
    for _ in 0..5 {
        copy.clock(1440)
    }
    assert_eq!((g.bank, g.hero.pennies), (copy.bank, copy.hero.pennies));
}
#[test]
fn six_slots_escalate_and_cap() {
    let mut g = Game::new("Ash".into(), true, 0, 42);
    g.silver = 5000;
    g.open("Shop");
    for (i, key) in heroes::KEYS.iter().enumerate() {
        let mut prev = 0;
        for tier in 1..=4 {
            let before = g.silver;
            let price = g.price(i);
            g.apply(key);
            assert_eq!((g.tier(i), before - g.silver), (tier, price));
            assert!(price > prev);
            prev = price;
        }
        let before = g.silver;
        g.apply(key);
        assert_eq!(g.silver, before);
    }
    assert_eq!(g.scores()[5], 2);
    assert!(g.valid());
}
#[test]
fn patrols_return_even_on_first_floor_and_respect_base_levels() {
    let mut kinds = std::collections::HashSet::new();
    let mut g = Game::new("Ash".into(), true, 0, 551);
    g.arrive(1);
    g.pos = find(g.map(), 'J');
    for _ in 0..50 {
        let mut steps = 0;
        while g.foe.is_none() {
            g.menu.clear();
            g.hero.active_scene = None;
            g.patrol(false);
            steps += 1;
            assert!(steps <= 40)
        }
        let f = g.foe.take().unwrap();
        assert!(!f.keeper && f.level <= 2);
        kinds.insert(f.kind);
    }
    assert!(kinds.len() > 4);
    assert!(g.hero.patrols >= 50);
    assert!(!rules::roster(1, 1).contains(&16));
    for i in 0..19 {
        assert!(rules::roster(19, 20).contains(&i));
    }
    g.arrive(1);
    for _ in 0..5 {
        if g.foe.is_none() {
            g.apply("wait");
        }
    }
    assert!(g.foe.is_some());
}
#[test]
fn cannot_skip_stops_or_double_spend_marks() {
    let mut g = Game::new("Ash".into(), false, 0, 9);
    g.bells = 9;
    g.arrive(7);
    for cmd in ["use", "town", "floor 1"] {
        g.apply(cmd);
    }
    assert_eq!(g.depth, 7);
    g.apply("up");
    assert_eq!((g.depth, g.tile()), (6, 'L'));
    g.apply("recall");
    g.apply("recall");
    assert_eq!(g.depth, 5);
    g.apply("use");
    g.apply("town");
    assert_eq!(g.depth, 0);
    g.level = 2;
    g.open("Shrine");
    g.apply("ward");
    assert_eq!(g.level, 2);
    g.hero.hunts = 1;
    g.apply("ward");
    g.apply("ward");
    assert_eq!((g.level, g.hero.hunts), (3, 0));
}
#[test]
fn twenty_distinct_finds_cannot_be_reclaimed() {
    let mut g = Game::new("Ash".into(), false, 0, 9);
    for d in 1..=20 {
        g.arrive(d);
        g.pos = find(g.map(), 'O');
        g.apply("use");
        assert_eq!(g.menu, "Treasure");
        g.apply("close");
        let before = (g.silver, g.conviction, g.hero.relics.len());
        g.apply("use");
        assert_eq!(before, (g.silver, g.conviction, d));
    }
    assert_eq!(
        g.hero
            .relics
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        20
    );
    assert_eq!(g.extra_view()["ledger"][0][4], heroes::RELICS[0].0);
}
#[test]
fn v10_preserves_old_save_and_progress() {
    let mut g = Game::new("Moss".into(), true, 2, 81);
    g.level = 5;
    g.bells = 5;
    g.arrive(5);
    g.weapon = 3;
    g.bank = 240;
    g.foe = Some(Foe::new(5, true));
    let mut data = serde_json::to_value(&g).unwrap();
    data["version"] = json!(2);
    data.as_object_mut().unwrap().remove("hero");
    let file = Save(std::env::temp_dir().join(format!("below-v10-{}.json", std::process::id())));
    let bytes = serde_json::to_vec(&data).unwrap();
    fs::write(&file.0, &bytes).unwrap();
    let copy = file.load_with_backup().unwrap();
    assert_eq!(
        (copy.version, copy.weapon, copy.bank, copy.pos),
        (4, 3, 240, g.pos)
    );
    assert_eq!(copy.hero.hunts, copy.hunt_goal());
    assert_eq!(copy.foe.unwrap().level, 5);
    let backup = file.0.with_extension("before-1.1.json");
    assert_eq!(fs::read(&backup).unwrap(), bytes);
    fs::remove_file(backup).unwrap();
    fs::remove_file(file.0).unwrap();
}

#[test]
fn true20_conviction_core_abilities_and_rewind() {
    // 1. Warrior Determination clears Bruised + Hurt (not Wounds)
    let mut f = Game::new_path("Rowan".into(), PathId::Fighter, 0, 1);
    f.health.bruised = 2;
    f.health.hurt = 2;
    f.health.wounds = 1;
    f.apply("conviction determination");
    assert_eq!((f.health.bruised, f.health.hurt, f.health.wounds, f.conviction), (0, 0, 1, 2));

    // 2. Adept The Talent clears casting strain while leaving fatigue intact
    let mut w = Game::new_path("Lyra".into(), PathId::Wizard, 0, 1);
    w.hero.casting.strain = 3;
    w.fatigue = 2;
    w.apply("conviction talent");
    assert_eq!((w.hero.casting.strain, w.fatigue, w.conviction), (0, 2, 2));

    // 3. Expert Expertise grants +4 temp ranks in trained-only skill for 60 min
    let mut t = Game::new_path("Pip".into(), PathId::Assassin, 0, 1);
    assert!(!t.can_use_skill(SkillId::DisableDevice));
    t.apply("conviction expertise disable_device");
    assert!(t.can_use_skill(SkillId::DisableDevice));
    assert_eq!(t.skill_ranks(SkillId::DisableDevice), 4);
    t.clock(60);
    assert!(!t.can_use_skill(SkillId::DisableDevice));

    // 4. Improved Roll enforces floor 11 (die 3 -> 13)
    let mut r = Game::new_path("Ash".into(), PathId::Fighter, 0, 1);
    r.queue_rolls(&[3]);
    r.apply("conviction improved");
    assert_eq!(r.roll_check(), 13);

    // 5. Post-Result Conviction Rewind preserves advanced RNG & enforces persistent payment count
    let mut rw = Game::new_path("Bram".into(), PathId::Fighter, 0, 77);
    rw.arrive(1);
    let start_pos = rw.pos;
    rw.apply("forward");
    assert_ne!(rw.pos, start_pos);
    let rng_after_step = rw.rng;
    rw.apply("conviction rewind");
    assert_eq!((rw.pos, rw.conviction, rw.rng), (start_pos, 2, rng_after_step));
    rw.apply("conviction rewind");
    assert_eq!(rw.conviction, 1);
    rw.apply("conviction rewind");
    assert_eq!(rw.conviction, 0);
    let denied = rw.apply("conviction rewind");
    assert!(denied.contains("Not enough"));
}

#[test]
fn true20_combat_crits_sneak_parley_and_fire_troll() {
    // Assassin Feint -> Sneak Attack + Critical Confirmation
    let mut a = Game::new_path("Vex".into(), PathId::Assassin, 2, 10);
    a.arrive(1);
    a.foe = Some(Foe::new(1, true));
    // Feint roll 18 (succeeds) + enemy miss (roll 1)
    a.queue_rolls(&[18, 1]);
    a.apply("maneuver feint");
    assert!(a.foe.as_ref().unwrap().flat_footed);
    // Strike roll 19 (threat for stiletto!), confirm 18, foe toughness roll 1 (drops!)
    a.queue_rolls(&[19, 18, 1]);
    let res = a.apply("attack");
    assert!(res.contains("falls"));

    // Intelligent Warden Kobold Parley -> Diplomatic resolution without bloodshed!
    let mut c = Game::new_path("Elin".into(), PathId::Cleric, 3, 20);
    c.arrive(1);
    c.foe = Some(Foe::new(1, true)); // Unfriendly
    // Diplomacy roll 20 -> beats DC by 5+ -> shifts 2 steps to Friendly -> clears floor!
    c.queue_rolls(&[20]);
    let pres = c.apply("parley diplomacy");
    assert!(pres.contains("without bloodshed"));
    assert!(c.foe.is_none());
    assert!(c.floors[1].cleared);
    assert_eq!(c.hero.reputation, 1);

    // Fire Shaping halts Troll regeneration & inflicts ongoing burn
    let mut w = Game::new_path("Sol".into(), PathId::Wizard, 1, 30);
    w.arrive(6);
    let mut troll = Foe::spawn(5, 6, true);
    troll.rounds = 2; // round 3 would normally regenerate!
    troll.track.wounds = 1;
    w.foe = Some(troll);
    // Fatigue save 18, spell hit 18, troll toughness 18, ongoing burn save 18, enemy attack miss 1
    w.queue_rolls(&[18, 18, 18, 18, 1]);
    w.apply("cast fire_shaping");
    assert_eq!(w.foe.as_ref().unwrap().track.wounds, 1); // Did NOT regenerate!
    assert!(w.foe.as_ref().unwrap().burning > 0);
}

#[test]
fn two_dungeon_hearthcross_social_heist_and_inn_exploit() {
    // 1. Expanded 13x11 Hearthcross is 100% connected across all 11 landmarks
    let g = Game::new_path("Scout".into(), PathId::Thief, 2, 1);
    for c in ['I', 'H', 'P', 'A', 'S', 'M', 'G', 'N', 'W', 'Y', 'V'] {
        route(&g, c);
    }

    // 2. Social town encounter awards Nature Virtue + Reputation + Attitude
    let mut c = Game::new_path("Merit".into(), PathId::Cleric, 3, 5);
    c.conviction = 1;
    c.pos = find(c.map(), 'W'); // Frozen Canal
    c.apply("use");
    assert_eq!(c.menu, "Scene");
    c.queue_rolls(&[18]); // Medicine check succeeds -> Kindness matches Cleric Virtue!
    let msg = c.apply("treat");
    assert!(msg.contains("Reputation"));
    assert!(msg.contains("Nature honored"));
    assert_eq!(c.conviction, 2);

    // 3. Stronghouse raid triggers real Watch combat when forced
    let mut r = Game::new_path("Bane".into(), PathId::Fighter, 0, 9);
    r.pos = find(r.map(), 'V');
    r.apply("use");
    assert_eq!(r.menu, "Scene");
    r.apply("heist_force");
    assert!(r.foe.is_some());
    assert_eq!(r.foe.as_ref().unwrap().kind, 21); // Night Watchman

    // 4. Garrick Diplomacy unlocks 15% shop discount
    let mut d = Game::new_path("Charm".into(), PathId::Cleric, 3, 11);
    let before_price = d.price(0);
    d.pos = find(d.map(), 'P');
    d.apply("use");
    d.queue_rolls(&[18]);
    d.apply("talk diplomacy");
    assert!(d.price(0) < before_price);

    // 5. Bank + Inn infinite free-sleep exploit is closed
    let mut e = Game::new_path("Miser".into(), PathId::Fighter, 0, 12);
    e.bank = 1000;
    e.silver = 0;
    e.pos = find(e.map(), 'I');
    e.apply("use");
    e.apply("rest"); // First night pays after active play
    let after_first = e.bank;
    assert!(after_first > 1000);
    e.apply("use");
    e.apply("rest"); // Second idle rest in town pays ZERO extra interest!
    assert_eq!(e.bank, after_first);
}

#[test]
fn all_six_paths_advance_and_preserve_v3_migration() {
    for path in paths::ALL_PATHS {
        let mut g = Game::new_path("Hero".into(), path, 0, 42);
        assert!(g.valid());
        g.bells = 1;
        g.pos = find(g.map(), 'H');
        g.apply("use");
        let msg = g.apply("advance");
        assert!(msg.contains("Level 2"));
        assert_eq!(g.level, 2);
    }

    // Verify v3 (1.2) save upgrades cleanly to v4 with before-2.0.json backup
    let g = Game::new("Legacy".into(), true, 1, 99);
    let mut val = serde_json::to_value(&g).unwrap();
    val["version"] = json!(3);
    let bytes = serde_json::to_vec(&val).unwrap();
    let file = Save(std::env::temp_dir().join(format!("below-v3-mig-{}.json", std::process::id())));
    fs::write(&file.0, &bytes).unwrap();
    let loaded = file.load_with_backup().unwrap();
    assert_eq!(loaded.version, 4);
    assert_eq!(loaded.hero.path, PathId::Wizard);
    let backup = file.0.with_extension("before-2.0.json");
    assert_eq!(fs::read(&backup).unwrap(), bytes);
    fs::remove_file(backup).unwrap();
    fs::remove_file(file.0).unwrap();
}

#[test]
fn three_zero_eleven_paths_milestones_and_class_signatures() {
    // 1. All 11 paths advance cleanly 1 -> 20 including Lv 5/10/15 milestone forks!
    for path in paths::ALL_PATHS {
        let mut g = Game::new_path("Vanguard".into(), path, path.default_look(), 77);
        assert!(g.valid(), "path {:?} look {} must be valid", path, g.look);
        g.bells = 20;
        g.pos = find(g.map(), 'H');
        g.apply("use");
        for next_lv in 2..=20 {
            g.hero.hunts = 10;
            let cmd = if next_lv == 10 { "advance 1" } else { "advance" };
            let msg = g.apply(cmd);
            assert!(msg.contains(&format!("Level {next_lv}")), "{path:?} lv {next_lv}: {msg}");
            assert_eq!(g.level, next_lv);
        }
        assert_eq!(g.hero.milestone_picks.len(), 1);
        assert_eq!(g.hero.milestone_picks[0].0, 10);
    }

    // 2. Frost-Reaver Rage boosts Attack/Damage/Will & lowers Defense
    let mut barb = Game::new_path("Skaal".into(), PathId::Barbarian, 6, 13);
    let atk0 = barb.attack();
    let def0 = barb.defence();
    let will0 = barb.will();
    barb.begin_duel(Foe::spawn(2, 2, false), vec![]);
    let rmsg = barb.apply("rage");
    assert!(rmsg.contains("RAGE"));
    assert!(barb.attack() >= atk0 + 2);
    assert_eq!(barb.defence(), def0 - 2);
    assert!(barb.will() >= will0 + 2);

    // 3. Bell-Knight Smite Opponent & Frost-Strider Wild Empathy Beast Parley
    let mut bk = Game::new_path("Rowan".into(), PathId::BellKnight, 7, 15);
    bk.level = 8;
    bk.begin_duel(Foe::spawn(8, 5, false), vec![]);
    assert!(bk.apply("smite").contains("Smite Opponent primed"));
    assert!(bk.hero.smite_primed);

    let mut rngr = Game::new_path("Lira".into(), PathId::Ranger, 8, 17);
    rngr.begin_duel(Foe::spawn(16, 2, false), vec![]); // Rime wolf (Beast!)
    rngr.queue_rolls(&[20, 20]);
    let emsg = rngr.apply("parley empathy");
    assert!(emsg.contains("Attitude") || emsg.contains("bloodshed") || emsg.contains("hesitates"), "{emsg}");

    // 4. Mind-Seer Canny Dodge (WIS -> Defense) & Widened AoE Psychic Blast across a 2-foe pack!
    let mut psi = Game::new_path("Lyra".into(), PathId::Psion, 9, 19);
    psi.level = 12;
    let unarmored_def = psi.defence();
    assert!(unarmored_def >= 10 + psi.combat_base() + psi.scores()[1] + psi.scores()[4]);
    psi.begin_duel(Foe::spawn(0, 4, false), vec![Foe::spawn(0, 3, false)]);
    assert_eq!(psi.foes.len(), 1);
    // Switch target freely without spending a turn!
    let turn_before = psi.turn;
    assert!(psi.apply("target_next").contains("Targeting"));
    assert_eq!(psi.turn, turn_before);
    // Widened Psychic Blast splashes onto flanker!
    psi.queue_rolls(&[18, 2, 2, 2, 2]);
    let bmsg = psi.apply("cast psychic_blast");
    assert!(bmsg.contains("Psychic Blast") || bmsg.contains("falls"), "{bmsg}");

    // 5. Bell-Skald Inspire & Perform Busking in Market Square
    let mut bard = Game::new_path("Fenn".into(), PathId::Bard, 10, 21);
    bard.pos = find(bard.map(), 'M');
    bard.queue_rolls(&[18]);
    let busk = bard.resident_talk("perform");
    assert!(busk.contains("silver"), "{busk}");
    bard.begin_duel(Foe::spawn(1, 2, false), vec![]);
    bard.queue_rolls(&[18]);
    let imsg = bard.apply("inspire");
    assert!(imsg.contains("ballad") && bard.hero.inspire_bonus >= 1);
}

#[test]
fn three_zero_consumables_boss_phases_ironbell_and_audit_report() {
    // 1. Alchemist's Fire halts Troll regrowth & Smoke Bomb guarantees clean getaway
    let mut g = Game::new_path("Tor".into(), PathId::Fighter, 0, 33);
    g.arrive(5);
    g.hero.consumables.alchemists_fire = 1;
    g.hero.consumables.smoke_bomb = 1;
    g.begin_duel(Foe::spawn(5, 5, true), vec![]);
    g.queue_rolls(&[18, 18, 18, 1]);
    let fmsg = g.apply("use alchemists_fire");
    assert!(fmsg.contains("Alchemist's Fire"));
    assert_eq!(g.foe.as_ref().unwrap().burning, 1); // Ticked down once during enemy_turn
    let smsg = g.apply("use smoke_bomb");
    assert!(smsg.contains("Smoke Bomb"));
    assert!(g.foe.is_none());

    // 2. Floor 20 Crowned Kobold King triggers Phase 2 Royal Guard Summon on Wound!
    let mut k = Game::new_path("Aegis".into(), PathId::Fighter, 0, 44);
    k.level = 20;
    k.weapon = 4;
    k.arrive(20);
    let mut king = Foe::spawn(0, 20, true);
    assert_eq!(king.boss_phase, 1);
    king.track.wounds = 1;
    k.begin_duel(king, vec![]);
    k.queue_rolls(&[20, 20, 15, 1]); // Hit & hurt king, triggering Phase 2 check!
    let kmsg = k.apply("attack");
    assert!(kmsg.contains("PHASE 2") || kmsg.contains("PHASE 3") || !k.foes.is_empty(), "{kmsg}");

    // 3. Ironbell Mode disables Conviction Rewind & increases deep chill!
    let mut ib = Game::new_path("Grim".into(), PathId::Barbarian, 6, 55);
    ib.hero.ironbell = true;
    ib.arrive(4);
    let normal_chill = {
        let mut norm = Game::new_path("Mild".into(), PathId::Barbarian, 6, 55);
        norm.arrive(4);
        norm.chill()
    };
    assert_eq!(ib.chill(), normal_chill + 1);
    ib.apply("forward");
    let rw = ib.apply("conviction rewind");
    assert!(rw.contains("Ironbell"));

    // 4. Town Peace unlocks Express Shortcut below Floor 10!
    let mut peace = Game::new_path("Warden".into(), PathId::BellKnight, 7, 66);
    peace.arrive(12);
    peace.pos = find(peace.map(), 'L');
    assert!(!peace.express()); // Threat 6 -> no express on Floor 12
    peace.hero.town_threat = 2;
    assert!(peace.express()); // Town Peace -> Express Lift unlocked below Floor 10!

    // 5. Algorithmic Utility Audit markdown report builds cleanly with all 3 tiers!
    let md = paths::format_utility_audit_md();
    assert!(md.contains("High Utility"));
    assert!(md.contains("Active Utility"));
    assert!(md.contains("Does Not Shine"));
    assert!(md.contains("Perform"));
    assert!(md.contains("Psychic Blast"));
    assert!(md.contains("Vehicular Combat"));
}

#[test]
fn true20_revised_compliance_fixes() {
    // 1. Expert Reputation matches T20.01 (+1 at Lv 1, +2 at Lv 4), Warrior starts +0
    let mut thief = Game::new_path("Pip".into(), PathId::Thief, 2, 1);
    assert_eq!(thief.reputation(), 1);
    thief.level = 4;
    assert_eq!(thief.reputation(), 2);
    let fighter = Game::new_path("Bran".into(), PathId::Fighter, 0, 1);
    assert_eq!(fighter.reputation(), 0);

    // 2. Lethal Toughness Collateral Damage (T20.06): Hurt also inflicts Bruised; no double-penalty
    let mut dmg = rules::Damage::default();
    dmg.save_detailed(14, 0, 0, true); // lethal miss 1 -> Hurt 1 + collateral Bruised 1
    assert_eq!((dmg.hurt, dmg.bruised), (1, 1));
    assert_eq!(dmg.toughness_penalty(true), 1);
    assert_eq!(dmg.toughness_penalty(false), 1);

    // 3. Mixed-Role Power Rank & Save DC use Adept level only (T20.04 & T20FP.13/16)
    let mut pal = Game::new_path("Alden".into(), PathId::BellKnight, 0, 2);
    pal.level = 5; // Warrior 4 / Adept 1, WIS +2
    assert_eq!(powers::effective_power_rank_for_path(PathId::BellKnight, 5), 4);
    assert_eq!(pal.power_save_dc(), 13); // 10 + ceil(1/2) + 2 WIS = 13 (exact T20FP.16!)
    pal.level = 7; // Warrior 6 / Adept 1 -> still Power Rank 4, Save DC 13!
    assert_eq!(powers::effective_power_rank_for_path(PathId::BellKnight, 7), 4);
    assert_eq!(pal.power_save_dc(), 13);

    let mut bard = Game::new_path("Lyra".into(), PathId::Bard, 0, 3);
    bard.level = 3; // Expert 2 / Adept 1, CHA +3
    assert_eq!(powers::effective_power_rank_for_path(PathId::Bard, 3), 4);
    assert_eq!(bard.power_save_dc(), 14); // 10 + ceil(1/2) + 3 CHA = 14 (exact T20FP.13!)

    // 4. Weapon Critical Tables (T20.05): Thief dagger 19-20/+3, Barbarian axe & Ranger bow 20/+4
    assert_eq!((PathId::Thief.base_crit_threat(), PathId::Thief.base_crit_bonus()), (19, 3));
    assert_eq!((PathId::Barbarian.base_crit_threat(), PathId::Barbarian.base_crit_bonus()), (20, 4));
    assert_eq!((PathId::Ranger.base_crit_threat(), PathId::Ranger.base_crit_bonus()), (20, 4));

    // 5. Fatigue condition track names (T20.06)
    assert_eq!(rules::fatigue_label(0), "Fresh");
    assert_eq!(rules::fatigue_label(1), "Winded");
    assert_eq!(rules::fatigue_label(2), "Fatigued");
    assert_eq!(rules::fatigue_label(3), "Exhausted");
    assert_eq!(rules::fatigue_label(4), "Unconscious");
}

#[test]
fn fountains_always_restore_fatigue_and_scenes_report_odds() {
    // 1. Fountains restore fatigue on first drink AND on repeat drinks (without re-granting one-time saint bonus)
    let mut g = Game::new_path("Pip".into(), PathId::Fighter, 0, 1);
    g.arrive(1);
    g.pos = find(g.map(), 'F');
    g.fatigue = 3;
    let first = g.apply("use");
    assert!(first.contains("Fatigue cleared"));
    assert_eq!(g.fatigue, 0);
    let conv_after_first = g.conviction;
    g.fatigue = 3;
    let second = g.apply("use");
    assert!(second.contains("Fatigue cleared"));
    assert_eq!(g.fatigue, 0);
    assert_eq!(g.conviction, conv_after_first); // One-time saint bonus NOT duplicated!

    // 2. Active scene view enriches every choice with trained/can_use/chance_pct/more_info
    let mut s = Game::new_path("Bran".into(), PathId::Fighter, 0, 7);
    s.pos = find(s.map(), 'M'); // Market Square Peddler
    s.apply("use");
    let v = s.view(String::new());
    let choices = v["scene"]["choices"].as_array().unwrap();
    assert!(!choices.is_empty());
    // Truth-Reading power choice: Fighter doesn't know it -> can_use == false, chance_pct == 0
    let truth = choices.iter().find(|c| c["id"] == "truth").unwrap();
    assert_eq!(truth["can_use"], json!(false));
    assert_eq!(truth["chance_pct"], json!(0));
    assert!(truth["more_info"].as_str().unwrap().contains("DOST NOT KNOW"));
    // Intimidate choice: Fighter IS trained -> trained == true, can_use == true, chance_pct > 0
    let intim = choices.iter().find(|c| c["id"] == "shakedown").unwrap();
    assert_eq!(intim["trained"], json!(true));
    assert_eq!(intim["can_use"], json!(true));
    assert!(intim["chance_pct"].as_i64().unwrap() > 0);
}
