use super::*;

// Per-floor stories live outside the rules. Index zero is town.
// title / message at the waypost / dilemma / act of mercy / temptation / news in town
pub const TALES: [[&str;6];21]=[
["","","","","",""],
["Lost Bell-Ringer","Pip is stuck below! From the keepsake go south past the hearth, into the blue ring. At the chain go east twice, then south to a white lamp.","Pip dangles over a pit! A silver box hangs on the other end. Pip's teeth chatter a merry tune.","Pull Pip up","Pull the box","Pip is home! He swears off bells till lunch."],
["The Widow's Ring","A widow waits by a white lamp. She paid for a wedding and got a funeral. Poor deal.","A ring sits in a sunken bell. A blue hand reaches for it.","Give it back","Keep the ring","Two happy shadows dance on the inn wall."],
["Face Value","The mint stamps real faces on coins. Find the white lamp fast!","A warm coin wears Hal's face and yells for help. Very loud coin.","Break stamp","Sell the coin","Hal hath his voice back! Alas, we miss the quiet."],
["Room for One","The lift holds one more. Find the lost rider by the white lamp.","A tin porter naps by heavy cash boxes. He hugs a ticket marked HOME.","Send porter","Send boxes","Huzzah! The tin porter oils the lift each dawn."],
["The Thirsty Saint","A white lamp marks a dry gate. One cup might wake the river.","A stone mouth gasps for water. Pearls gleam behind its teeth.","Pour the cup","Take pearls","Rain falls on the inn roof. Only the roof. Odd."],
["The Second Cup","A white lamp shines by the lower pool. A second sky sleeps in it.","A boy in the pool holds up a cup. Ripples spell THANK YOU.","Fill his cup","Drain pool","Verily, the well now tastes of apples."],
["The Last Page","A white flame burns underwater in the book stacks. Save what thou canst.","Dry one book: a list of lost names, or a rich cellar map?","Save names","Take the map","Elin reads one saved name each dusk."],
["The Flood Gate","Hark! Something knocks behind the water gate. Find the white lamp.","Tiny paper boats bump the gate. Each holds a letter from below.","Open gate","Fish for coin","Every door in town got a wet letter today."],
["Upside-Down Dog","A white lamp shines upside down. So is the house beside it.","A dog sits on the ceiling by a coin bag. He is trying very hard to get down.","Build a ramp","Shake bag","A good dog now naps on the inn ceiling."],
["Wrong Way Home","A white lamp always shines north, no matter where thou facest.","A lost guide's compass points to his own heart. He asks for a song.","Sing him home","Sell compass","The guide now walks folk across the square."],
["Name for Sale","A girl sold her name for a summer. Go to the white lamp.","Two tickets lie on a desk: SUMMER and NELL.","Free Nell","Sell summer","Nell hath chalked her name on every wall. Twice."],
["Honest Echo","One voice by the white lamp tells the truth. It sounds just like thee.","Thine echo offers silver to go home in thy place.","Let it speak","Take silver","The well now answers before folk even ask."],
["The Cold Forge","A smith left his hands in the white fire. He wants them back.","Two iron gloves grip a gold bar. They tap a marching beat.","Free hands","Take gold","Two iron gloves now pump the forge fire."],
["The Coal King","A royal cart waits by the white lamp. Its driver is long gone.","It holds the last coal. A note begs one warm night for the poor.","Send cart","Sell coal","Huzzah! Every chimney in town puffs smoke."],
["The Blue Anvil","Follow the white flame to an anvil. Hit it only if thou meanest it.","A smith in blue glass blinks once for yes. His silver tongue sits on the anvil.","Break glass","Take tongue","A smith with a silver voice sings all day."],
["Last Cart","A white lamp marks the last rail stop. The driver waits for a bell.","Stone folk hold tickets. The coin box is full. The brake is stuck.","Free brake","Rob the box","The rail cart rolls in at dawn. Nobody gets off. Spooky."],
["Note in Ice","A pale lamp glows past the killer frost. Warm thy coat first!","Tiny bells freeze in a flock. One twitches like a spring bird.","Free bells","Bag brass","Tiny bells nest under roofs like birds."],
["Hold Thy Breath","A white lamp guards a singer's last breath. Watch the black ice!","A glass jar hums in thy hand. A voice asks what the sky looks like.","Open jar","Sell song","A sweet song floats over the square at noon."],
["The Last Fire","One lamp burns in the dead cold. Find its keeper.","An old man guards a fire on a gold plate. He needs a break.","Take watch","Take gold","An old man naps by the inn fire at last."],
["A Seat for Thee","One last white lamp burns for the last singer. Mind thy toes!","Thy seat waits. A crown sits beneath it. Twenty voices ask for one last note.","Join song","Take crown","Huzzah! Every soul in town sings the final note."],
];

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Journey {
    pub path: String,
    pub visits: Vec<char>,
    pub vows: Vec<String>,
    pub choices: [u8; 21],
    pub leads: [bool; 21],
    pub lost: bool,
    pub cold: u32,
    pub cold_checks: i32,
    pub bruises: i32,
    pub revision: u64,
    pub travel: u32,
    pub last_news: usize,
    pub guard: bool,
    pub omen: bool,
    pub last_action: String,
    pub last_result: String,
}
pub fn cadence(temp: i32, winter: bool) -> u32 {
    match (temp, winter) {
        (..=-21, false) => 1,
        (..=-21, true) | (-20..=-1, false) => 10,
        (-20..=-1, true) | (0..=39, false) => 60,
        _ => 0,
    }
}
impl Game {
    pub fn temperature(&self) -> i32 {
        if self.depth == 0 {
            return 58;
        }
        if self.floors[self.depth].lit {
            return 44;
        }
        if self.tile() == 'Z' {
            return -24;
        }
        [
            0, 36, 32, 29, 24, 21, 18, 14, 11, 9, 6, 3, 0, -1, -4, -7, -10, -13, -16, -18, -20,
        ][self.depth]
    }
    pub fn warm(&mut self) {
        self.journey.cold = 0;
        self.journey.cold_checks = 0;
        self.heat = 100;
    }
    pub fn weather(&mut self, mins: u32) {
        let temp = self.temperature();
        let period = cadence(temp, self.cloak > 0);
        if temp >= 40 {
            self.warm();
            return;
        }
        if period == 0 {
            self.journey.cold = 0;
            return;
        }
        let mut left = mins;
        while left > 0 && !self.health.dying {
            left -= 1;
            if temp < -20 {
                let die = self.roll();
                if self.cloak > 0 {
                    if die + self.tough() - self.journey.bruises < 17 {
                        self.journey.bruises += 1;
                        if self.journey.bruises >= 3 {
                            self.fatigue = (self.fatigue + 1).min(4);
                            self.journey.bruises = 0
                        }
                    }
                } else {
                    self.health.save(die, self.tough(), 2);
                }
            }
            self.journey.cold += 1;
            if self.journey.cold >= period {
                self.journey.cold = 0;
                let still = if self.journey.last_action == "wait" {
                    4
                } else {
                    2
                };
                let bonus = if self.roll() + self.skill(0) + self.training[2] >= 15 {
                    still
                } else {
                    0
                };
                let dc = 15 + self.journey.cold_checks;
                let die = self.roll();
                let fort = die + self.fort() + bonus + self.cloak;
                self.journey.cold_checks += 1;
                if fort < dc {
                    if self.journey.guard {
                        self.journey.guard = false
                    } else if self.fatigue < 4 {
                        self.fatigue += 1;
                    } else if self.health.disabled {
                        self.health.dying = true
                    } else {
                        self.health.disabled = true
                    }
                }
                self.log.push(format!(
                    "Cold {temp}°F • Fortitude {fort} vs DC {dc} • Fatigue {}",
                    self.fatigue
                ))
            }
        }
    }
    pub fn clue(&self) -> String {
        let d = self.depth;
        if d == 0 {
            return self.news();
        }
        if self.journey.choices[d] > 0 {
            return self.result(d);
        }
        text(TALES[d][1])
    }
    pub fn news(&self) -> String {
        if self.journey.last_news == 0 {
            return text("Twenty bells fell down the well. Town went quiet.");
        }
        self.result(self.journey.last_news)
    }
    fn result(&self, d: usize) -> String {
        if self.journey.choices[d] == 1 {
            text(TALES[d][5])
        } else if d == 1 {
            text("Pip climbed out alone. He will not speak to thee.")
        } else {
            format!("{} • Thy silver is safe. The lamp went dark.", TALES[d][0])
        }
    }
    pub fn story(&mut self, mercy: bool) -> String {
        let d = self.depth;
        self.menu.clear();
        if d == 0 || self.tile() != 'W' || self.journey.choices[d] != 0 {
            return self.hint();
        }
        self.journey.choices[d] = if mercy { 1 } else { 2 };
        self.journey.last_news = d;
        if mercy {
            self.conviction += 1;
            self.journey.guard = true;
            let stair = find(self.map(), 'S');
            self.floors[d].seen.push(stair);
            self.floors[d].gate = true;
            self.floors[d].lit = true;
            self.warm();
        } else {
            self.bank += 20 + 2 * d as i32;
        }
        self.menu = "After".into();
        self.result(d)
    }
    pub fn quick_trip(&mut self, c: char) -> String {
        if self.depth != 0 || !self.journey.visits.contains(&c) {
            return self.hint();
        }
        self.pos = find(self.map(), c);
        self.prev = self.pos;
        self.interact()
    }
    pub fn rest_turn(&mut self) -> String {
        self.advance();
        if !self.health.dying {
            if let Some(report) = self.patrol(true) {
                self.prev = self.pos;
                return report;
            }
        }
        self.hint()
    }
    pub fn town_milestone(&self) -> usize {
        self.journey.choices.iter().filter(|&&c| c == 1).count()
    }
    pub fn extra_view(&self) -> Value {
        let d = self.depth;
        let temp = self.temperature();
        let cadence = cadence(temp, self.cloak > 0);
        let next = cadence.saturating_sub(self.journey.cold);
        let mut ledger = vec![];
        for n in 1..=20 {
            if self.journey.choices[n] > 0
                || self.journey.leads[n]
                || self.floors[n].drank
                || self.hero.finds[n]
            {
                ledger.push(json!([
                    n,
                    TALES[n][0],
                    if self.journey.choices[n] > 0 {
                        self.result(n)
                    } else {
                        text(TALES[n][1])
                    },
                    self.floors[n].drank,
                    if self.hero.finds[n] {
                        heroes::RELICS[n - 1].0
                    } else {
                        ""
                    }
                ]))
            }
        }
        let exits: Vec<_> = self.floors[d]
            .seen
            .iter()
            .filter(|p| at(self.map(), **p) == 'U')
            .collect();
        json!({"temp":temp,"next":next,"dc":15+self.journey.cold_checks,
    "hearth":exits.first(),"news":self.news(),"saved":self.town_milestone(),
    "tale":TALES[d],"ledger":ledger,"clue":self.clue(),"resolved":self.journey.choices[d],"lock":if d>0 {let (q,a,b,_)=LOCKS[d-1];[q,a,b]}else{["","",""]}})
    }
}

// Text, displayed options, and the solution share one source in the engine.
pub const LOCKS:[(&str,&str,&str,bool);20]=[
 ("Four knocks. Two knocks. Halve it each time. What comes next?","One knock","Three knocks",true),
 ("The bronze bell drops lower than the iron bell on the scale. Which is heavier?","Iron bell","Bronze bell",false),
 ("A stamp prints letters backwards. What must it say to stamp SUN?","NUS","SUN",true),
 ("Break the pattern at the fourth bell! Iron, brass, iron...","Brass","Iron",false),
 ("Two buckets hold 3 cups each. Thou pourest 4 cups in. How many cups still fit?","One","Two",false),
 ("Well One fills in 2 hours. Its twin takes 4. Which fills first?","Well One","The twin",true),
 ("Water runs downhill. Red pipe slopes up. Blue pipe slopes down. Which way?","Red","Blue",false),
 ("Each gear turns the next backwards. Turn gear 1 right. Which way turns gear 3?","Right","Left",true),
 ("A mirror shows a ring on thy twin's left hand facing thee. Which hand of thine wears it?","Left","Right",false),
 ("Face north. Turn left twice, then step backwards. Which way didst thou go?","North","South",true),
 ("Read right to left: DLOG RO ECI. Which word comes first?","Gold","Ice",false),
 ("Thine echo lies! It says the door is shut. What dost thou do?","Walk through","Open it",true),
 ("The order is fire, hammer, water. What comes right before water?","Hammer","Fire",true),
 ("The fire burns 2 coals a day. Thou hast 6 coals. How many days?","Two days","Three days",false),
 ("Hit only the cold bar! One glows red. One is frosty.","Red bar","Frosty bar",false),
 ("A cart rolls past 4 posts. How many gaps lie between post 1 and post 4?","Three","Four",true),
 ("Finish the beat: Long, short, short. Long, short...","Short","Long",true),
 ("Six singers hold a note. Half stop for air. How many still sing?","Two","Three",false),
 ("Start on 5. Go up 2 steps, then down 1. Where art thou?","Six","Four",true),
 ("All 20 bells sing, save the one in thy hand. How many answer?","Twenty","Nineteen",false),
];
