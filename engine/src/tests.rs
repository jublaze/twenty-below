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
        for c in ['B', 'K', 'F', 'U'] {
            route(&g, c);
        }
        for c in ['B', 'K', 'F', 'S', 'U', 'T', 'L'] {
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
                for c in ["armor", "weapon", "cloak"] {
                    g.apply(c);
                }
                if g.food < 3 || g.water < 3 {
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
                if !go(&mut g, 'K') || !go(&mut g, 'B') {
                    continue;
                }
                g.apply("use");
                assert_eq!(g.bells, d);
                g.apply("close");
                if go(&mut g, 'S') {
                    g.apply("use");
                    g.apply("town");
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
