//! A camera fixture. These encounter beats are deliberately deterministic.
use std::io::{self, BufRead, Write};

const STEP: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Walk,
    Duel,
    Home,
}

#[derive(Debug)]
struct Run<'a> {
    map: Vec<&'a [u8]>,
    pos: (i32, i32),
    previous: (i32, i32),
    heading: usize,
    phase: Phase,
    turn: u32,
    wizard: bool,
    gate: bool,
    token: bool,
    cache: bool,
    drank: bool,
    hits: u8,
    power: bool,
}

impl<'a> Run<'a> {
    fn new(data: &'a str, wizard: bool) -> Self {
        let map: Vec<_> = data.lines().map(str::as_bytes).collect();
        assert!(map.len() == 7 && map.iter().all(|row| row.len() == 9));
        assert_eq!(map[1][1], b'S');
        assert_eq!(map[5][1], b'L');
        Self {
            map,
            pos: (1, 1),
            previous: (1, 1),
            heading: 1,
            phase: Phase::Walk,
            turn: 0,
            wizard,
            gate: false,
            token: false,
            cache: false,
            drank: false,
            hits: 0,
            power: true,
        }
    }
    fn tile(&self, (x, y): (i32, i32)) -> u8 {
        *self
            .map
            .get(y as usize)
            .and_then(|row| row.get(x as usize))
            .unwrap_or(&b'#')
    }
    fn hint(&self) -> &'static str {
        match self.tile(self.pos) {
            b'S' if self.token => "The chain is singing. Use the stair to return home.",
            b'S' => "Walk east to the hanging rope. Bring the silver bell back here.",
            b'J' => "The rope runs south. Running water echoes from the east.",
            b'K' => "The frost drake is gone. A bell sounds to the east.",
            b'F' if !self.drank => "Cold water falls from a cracked bell. Drink?",
            b'F' => "Under the water you glimpse a chain leading back to the stair.",
            b'B' if !self.token => "A silver bell lies in the frost. Take it?",
            b'B' => "Return west, or follow the strange blue glow south.",
            b'L' if !self.gate => "The stair chain! Pull it to open the northern grille.",
            b'L' => "North leads home. Something glitters in the east.",
            b'V' if !self.cache => "A purse frozen to the stones. Collect it?",
            b'G' => "The grille is open. The stair lies north.",
            _ if self.token => "The bell grows warmer as you approach the stair.",
            _ => "Your footsteps break the silence.",
        }
    }
    fn apply(&mut self, cmd: &str) -> &'static str {
        if cmd == "look" {
            return self.hint();
        }
        if cmd == "reset" || (self.phase == Phase::Home && cmd == "use") {
            self.pos = (1, 1);
            self.previous = self.pos;
            self.heading = 1;
            self.turn = 0;
            self.gate = false;
            self.cache = false;
            self.drank = false;
            self.token = false;
            self.phase = Phase::Walk;
            self.hits = 0;
            self.power = true;
            return self.hint();
        }
        if self.phase == Phase::Home {
            return "You made it home. Play again?";
        }
        if self.phase == Phase::Duel {
            match cmd {
                "retreat" => {
                    self.pos = self.previous;
                    self.phase = Phase::Walk;
                    self.turn += 1;
                    return "You break away. The drake holds its ground.";
                }
                "attack" => self.hits += 1,
                "power" if self.power => {
                    self.hits += 2;
                    self.power = false;
                }
                _ => return "Choose a combat action.",
            }
            self.turn += 1;
            if self.hits >= 3 {
                self.phase = Phase::Walk;
                return self.hint();
            }
            return if cmd == "power" {
                "The drake staggers. Finish it!"
            } else {
                "A glancing blow. The drake snaps back."
            };
        }
        match cmd {
            "left" | "right" => {
                self.heading = (self.heading + if cmd == "left" { 3 } else { 1 }) % 4;
                self.hint()
            }
            "role" if self.turn == 0 => {
                self.wizard = !self.wizard;
                self.hint()
            }
            "forward" | "back" => {
                let (dx, dy) = STEP[self.heading];
                let d = if cmd == "back" { -1 } else { 1 };
                let next = (self.pos.0 + d * dx, self.pos.1 + d * dy);
                let t = self.tile(next);
                if t == b'#' {
                    return "The way is sealed.";
                }
                if t == b'G' && !self.gate {
                    return "A heavy grille. The chain is on the far side.";
                }
                self.previous = self.pos;
                self.pos = next;
                self.turn += 1;
                if t == b'K' && self.hits < 3 {
                    self.phase = Phase::Duel;
                    return "A frost drake bars the passage!";
                }
                if t == b'T' {
                    self.pos = (1, 5);
                    self.heading = 0;
                    return "The world folds. Pull the familiar chain.";
                }
                self.hint()
            }
            "use" => {
                let message = match self.tile(self.pos) {
                    b'B' if !self.token => {
                        self.token = true;
                        "Silver bell recovered. Go west or brave the blue light to the south."
                    }
                    b'L' if !self.gate => {
                        self.gate = true;
                        "Iron scrapes above. North to the stair, east for silver."
                    }
                    b'F' if !self.drank => {
                        self.drank = true;
                        self.power = true;
                        "The spring restores your special move."
                    }
                    b'V' if !self.cache => {
                        self.cache = true;
                        "You pocket 20 silver. Head west to the chain."
                    }
                    b'S' if self.token => {
                        self.phase = Phase::Home;
                        "The inn falls silent as the little bell rings."
                    }
                    _ => return self.hint(),
                };
                self.turn += 1;
                message
            }
            _ => "That action is unavailable.",
        }
    }
    fn reply(&self, msg: &str) -> String {
        // The protocol uses only internal labels, integers and booleans.
        format!(
            r#"{{"x":{},"y":{},"heading":{},"phase":"{:?}","turn":{},"wizard":{},"gate":{},"bell":{},"cache":{},"hits":{},"power":{},"tile":"{}","msg":"{}"}}"#,
            self.pos.0,
            self.pos.1,
            self.heading,
            self.phase,
            self.turn,
            self.wizard,
            self.gate,
            self.token,
            self.cache,
            self.hits,
            self.power,
            self.tile(self.pos) as char,
            msg
        )
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args().nth(1).expect("pass path to bellworks.txt");
    let data = std::fs::read_to_string(path)?;
    let mut run = Run::new(&data, false);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let cmd = line?;
        if cmd == "quit" {
            break;
        }
        let msg = run.apply(&cmd);
        writeln!(out, "{}", run.reply(msg))?;
        out.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const MAP: &str = include_str!("../../client/bellworks.txt");
    fn play(r: &mut Run, seq: &str) {
        for c in seq.chars() {
            r.apply(match c {
                'w' => "forward",
                's' => "back",
                'a' => "left",
                'd' => "right",
                'e' => "use",
                'x' => "retreat",
                '1' => "attack",
                '2' => "power",
                _ => panic!(),
            });
        }
    }
    #[test]
    fn controls_are_not_turns() {
        let mut r = Run::new(MAP, false);
        play(&mut r, "saaaawss");
        assert_eq!((r.pos, r.turn, r.heading), ((1, 1), 2, 1));
        play(&mut r, "dww");
        assert_eq!(r.pos, (1, 2));
        assert!(!r.gate);
    }
    #[test]
    fn both_roles_and_both_returns() {
        for wizard in [false, true] {
            for shortcut in [false, true] {
                let mut r = Run::new(MAP, wizard);
                play(&mut r, "wwwdww");
                assert_eq!(r.phase, Phase::Duel);
                play(&mut r, "wwe2");
                let turn = r.turn;
                play(&mut r, "2");
                assert_eq!((r.hits, r.turn), (2, turn));
                play(&mut r, "1awwwe");
                assert!(r.token);
                if shortcut {
                    play(&mut r, "dww");
                    assert_eq!((r.pos, r.heading), ((1, 5), 0));
                    play(&mut r, "edwwwesssawwww");
                    assert!(r.cache && r.gate);
                } else {
                    play(&mut r, "sssdssasss");
                }
                assert_eq!(r.pos, (1, 1));
                play(&mut r, "e");
                assert_eq!(r.phase, Phase::Home);
            }
        }
    }
    #[test]
    fn spring_and_retreat() {
        let mut r = Run::new(MAP, true);
        play(&mut r, "wwwdww2x");
        assert_eq!(r.pos, (4, 2));
        play(&mut r, "sawwwe");
        assert!(r.power);
        play(&mut r, "sssdww");
        assert_eq!(r.phase, Phase::Duel);
        play(&mut r, "1");
        assert_eq!(r.phase, Phase::Walk);
        r.apply("reset");
        assert_eq!(r.reply(""), Run::new(MAP, true).reply(""));
    }
}
