use super::*;

// Per-floor stories live outside the rules. Index zero is town.
// title / message at the waypost / dilemma / act of mercy / temptation / news in town
pub const TALES: [[&str;6];21]=[
["","","","","",""],
["The missing bell ringer","Pip is still below! Go south from the keepsake past the hearth. Step into the blue ring. At the chain go east twice, then south. Look for a white lantern.","Pip hangs above the pit. A silver box hangs from the other end of the rope. Pip’s teeth play a merry tune.","Haul Pip up","Haul the box up","Pip is home and has sworn off bells until lunch."],
["The widow’s wedding","A widow waits under a white lamp. She paid for a wedding and got a funeral. Poor value, says she.","A ring lies in a drowned bell. A blue hand reaches for it. On the stone, a bride has carved two names.","Return the ring","Pocket the ring","Two shadows dance on the inn wall."],
["Face value","The mint stamps a living face on every coin. Find the lamp before the last face fades.","A press holds a warm coin. It wears Hal’s face and shouts for help. The tax man would be proud.","Break the stamp","Sell the coin","Hal has his voice again. We miss the quiet."],
["Room for one","The cage has room for one more. Look under the white light for the missing rider.","A tin porter sleeps beside a stack of cash boxes. He clutches a ticket marked HOME.","Send the porter","Send the boxes","The tin porter oils the lift each dawn."],
["The thirsty saint","White light marks a sealed spillway. One small cup might wake the river.","An old stone mouth gasps for rain. Behind its teeth lies a row of pearls.","Tip the cup","Take the pearls","Rain drums on the inn roof. Only the roof."],
["The second cup","The lower basin holds a second sky. The white lamp marks its shore.","A lad in the pool holds up a cup. Ripples spell out THANK YOU before thy hand has moved.","Fill his cup","Drain the basin","The well now tastes faintly of apples."],
["The last page","In the deep stacks a white flame burns under water. Save what thou canst.","One book can be dried by the lamp. A list of lost names or a map to a rich man’s cellar?","Save the names","Find the cellar","The shrine keeper reads a name each dusk."],
["The flood gate","Something knocks from the other side of the gate. Find the lamp above the lock.","A tiny fleet of paper boats knocks at the gate. Each bears a letter from someone lost below.","Open the gate","Fish for silver","Every door in town has a wet letter."],
["East of yesterday","A lamp points down at its own shadow. The house next door is upside down.","A dog on the ceiling guards a bag of coins. He cannot get down. He is trying very hard.","Build a ramp","Shake the bag","A dog sleeps on the ceiling of the inn."],
["The wrong way home","Beyond the last turn a white light shines north, no matter which way ye face.","A lost guide holds a compass that points to his own heart. He offers to sell it for the price of a song.","Sing him home","Sell the compass","The guide now leads folk across the square."],
["A name for sale","A child has traded her name for a summer. The bill is due at the white lantern.","A clerk lays two tickets on the desk. One reads SUMMER. The other reads NELL.","Free Nell","Cash in summer","Nell has written her name on every wall."],
["The honest echo","One voice beneath the lamp tells the truth. It sounds very like thine own.","An echo asks to go home in thy place. It offers a pouch of silver if thou wilt stay silent.","Let it speak","Take the hush money","The well answers before anyone speaks."],
["The cold crucible","A smith left his last cast in the white fire. He wants his hands back.","Two iron gloves grip a bar of gold. The fingers tap an old marching tune.","Free the hands","Take the gold","A pair of gloves works the bellows."],
["The coal king","A royal cart stands by the lamp. Its driver has been dead for years.","The cart holds the last coal in the mine. A note asks for one warm night at the poorhouse.","Send the cart","Sell the coal","For once, every chimney smokes."],
["The blue anvil","Follow the white flame to an anvil. Strike it only if ye mean it.","A smith trapped in blue glass blinks once for yes. His silver tongue lies on the anvil.","Break the glass","Take the tongue","A smith with a silver voice sings at work."],
["Last tram","A white lamp still marks the last stop. The driver wants to hear a bell.","A row of stone folk wait with tickets in hand. The fare box is full. The brake is stuck.","Free the brake","Empty the box","The tram arrives at dawn. Nobody gets off."],
["A note in ice","A pale lamp shines past the killing frost. Warm thy coat before crossing.","A flock of tiny bells hangs in the ice. One flutters as if it has heard the spring.","Free the flock","Bag the brass","Bells nest under the eaves like swallows."],
["Hold thy breath","A white light guards the last breath of a singer. Mind the dark blue ice.","A glass jar hums against thy palm. A voice inside asks what the sky looks like.","Open the jar","Sell the song","A song drifts over the square at noon."],
["The last fire","A single lamp burns where no breath can live. Seek the keeper of the flame.","An old man tends a fire on a plate of gold. He has been waiting for someone to take his watch.","Tend the fire","Take the plate","An old man sleeps by the hearth at last."],
["A seat for thee","One white light still burns for the last singer. Beware the crossing.","Thy chair is empty. Under it lies a crown. The twenty voices ask for one last note.","Join the choir","Take the crown","Every voice in town joins in the final song."],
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
                    "Cold {temp}°F • Fortitude {fort} vs {dc} • fatigue {}",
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
            return text("The bells went down the well. The town went quiet.");
        }
        self.result(self.journey.last_news)
    }
    fn result(&self, d: usize) -> String {
        if self.journey.choices[d] == 1 {
            text(TALES[d][5])
        } else if d == 1 {
            text("Pip climbed out alone and will not speak to thee.")
        } else {
            format!("{} • The silver is safe. The lamp went dark.", TALES[d][0])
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
 ("Four knocks. A pause. Two knocks. A pause. The last visitor wrote: halve it each time.","One knock","Three knocks",true),
 ("The bronze bell sinks deeper when hung on the left. The beams are level when empty. Which is heavier?","The iron bell","The bronze bell",false),
 ("A coin stamp cuts the letters backwards. What must the stamp say for a coin to read SUN?","NUS","SUN",true),
 ("A notice says: At the fourth bell, break the pattern. Iron, brass, iron…","Brass","Iron",false),
 ("Two buckets hold three cups each. Pour four cups in. How many cups will still fit?","One","Two",false),
 ("A well fills in two hours. Its twin takes four. Which fills first if both start empty?","The first","The twin",true),
 ("Water flows downhill. The red pipe slopes up. The blue pipe slopes down. Where will the water go?","Red","Blue",false),
 ("The sluice wheel turns the next wheel backwards. Turn the first to the right. Which way does the third go?","Right","Left",true),
 ("A mirror shows a ring on the left hand of a figure facing thee. Which of thy hands wears it? Think of the figure as a person.","Left","Right",false),
 ("Face north. Turn left twice and take a step backwards. Which way didst thou travel?","North","South",true),
 ("On a sign read from right to left: DLOG RO ECI. Which comes first?","Gold","Ice",false),
 ("Thy echo lies. It says the door is shut. What should ye do?","Walk through","Open the door",true),
 ("The order is flame, hammer, water. Which comes just before the water?","Hammer","Flame",true),
 ("The forge uses two coals a day. Six coals remain. How long can it burn?","Two days","Three days",false),
 ("Strike only the cold metal. One bar glows red. One is covered in frost.","The red bar","The frosty bar",false),
 ("A cart goes past four posts. How many spaces lie between the first and fourth?","Three","Four",true),
 ("Sing the missing beat. Long, short, short. Long, short…","Short","Long",true),
 ("A choir of six holds a note. Half stop for breath. How many sing?","Two","Three",false),
 ("The tune climbs two steps then falls one. Starting on five, where does it stop?","Six","Four",true),
 ("All twenty sing except the bell in thy hands. How many voices answer?","Twenty","Nineteen",false),
];
