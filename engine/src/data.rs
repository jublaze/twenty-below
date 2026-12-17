pub const TITLES: [&str; 21] = [
    "Hearthcross",
    "The Bellworks",
    "Widow's Rope",
    "The Mint",
    "The Hollow Belfry",
    "The Cisterns",
    "The Thirsting Stair",
    "The Weir",
    "Low Water",
    "The Inverted Ward",
    "False North",
    "The Name Market",
    "House of Echoes",
    "The Quiet Forges",
    "Smelter's Lung",
    "The Blue Anvil",
    "The Final Casting",
    "The Still Choir",
    "The Empty Pew",
    "A Rest for Breath",
    "Twenty Below",
];
pub const LINES: [&str; 21] = [
    "Twenty bells fell through the well. Bring back their voices.",
    "The bell is warm. A child's tooth rattles inside.",
    "There are two shadows at your feet. One of them is waving.",
    "The mint stamped coins with the faces of the missing.",
    "Four bells ring in the well. A fifth answers from underwater.",
    "The first cistern holds rain that has yet to fall.",
    "A cup floats past, still warm from the inn.",
    "Your reflection reaches for the bell before you do.",
    "Every well in town goes dry for the space of one breath.",
    "A chalk map of this room shows a door in the ceiling.",
    "The compass spins. A voice calls you by your first name.",
    "A brass tag on the bell names its price. One summer.",
    "The echo goes home without you.",
    "The smiths made bells here, then melted down their hammers.",
    "The soot holds a perfect impression of your hand.",
    "A line of blue sparks climbs out of sight.",
    "The casting bears tomorrow's date.",
    "The choir has been holding a single note for a century.",
    "An empty seat. Inside the hymnal, a sketch of the inn.",
    "The note is fading. You can hear the town breathing.",
    "The last bell is silent. It needs the other nineteen. Take it home.",
];
pub const SAINTS: [&str; 14] = [
    "Urgency",
    "Joy",
    "Fear",
    "Anger",
    "Sadness",
    "Serenity",
    "Apprehension",
    "Annoyance",
    "Pensiveness",
    "Ecstasy",
    "Terror",
    "Rage",
    "Grief",
    "Dreamer",
];
pub fn floors() -> Vec<Vec<String>> {
    include_str!("floors.txt")
        .replace('\r', "")
        .trim()
        .split("\n\n")
        .map(|f| f.lines().map(String::from).collect())
        .collect()
}
pub fn at(map: &[String], p: [i32; 2]) -> char {
    map.get(p[1] as usize)
        .and_then(|s| s.as_bytes().get(p[0] as usize))
        .copied()
        .unwrap_or(b'#') as char
}
pub fn find(map: &[String], c: char) -> [i32; 2] {
    for (y, s) in map.iter().enumerate() {
        if let Some(x) = s.find(c) {
            return [x as i32, y as i32];
        }
    }
    panic!("missing {c}")
}
pub fn step([x, y]: [i32; 2], h: usize) -> [i32; 2] {
    let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][h % 4];
    [x + dx, y + dy]
}
