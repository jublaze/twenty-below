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
                || (c == 'G' && !g.floors[g.depth].gate)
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
    duel.apply("power");
    assert!(hearth.ends_with(&duel.log[0]));
    assert!(g.floors[1].lit);
    assert_eq!(g.casts.len(), 1);
    assert_eq!(duel.casts.len(), 1);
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
    assert_eq!((last.kind, last.attack, last.defense), (0, 22, 33));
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
        assert!(g.casts.is_empty());
        g.fatigue = 0;
        g.apply("talent");
        assert_eq!(g.casts.len(), 1);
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
        "1,1,1,1,1,1,5,0",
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
            g.patrol(false);
            steps += 1;
            assert!(steps <= 13)
        }
        let f = g.foe.take().unwrap();
        assert!(!f.keeper && f.level <= 2);
        kinds.insert(f.kind);
    }
    assert!(kinds.len() > 4);
    assert_eq!(g.hero.patrols, 50);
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
        (3, 3, 240, g.pos)
    );
    assert_eq!(copy.hero.hunts, copy.hunt_goal());
    assert_eq!(copy.foe.unwrap().level, 5);
    let backup = file.0.with_extension("before-1.1.json");
    assert_eq!(fs::read(&backup).unwrap(), bytes);
    fs::remove_file(backup).unwrap();
    fs::remove_file(file.0).unwrap();
}
