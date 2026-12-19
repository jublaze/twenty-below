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
    "Twenty bells fell down the well. Bring them home.",
    "Warm bell! A child's tooth rattles inside.",
    "Two shadows stand at thy feet. One waves.",
    "The mint stamped lost faces onto coins.",
    "Four bells ring. A fifth answers from underwater.",
    "This tank holds rain that hath not fallen yet.",
    "A warm inn cup floats past thee.",
    "Thy reflection grabs the bell before thou dost.",
    "Every well in town runs dry for one breath.",
    "A chalk map puts a door in the ceiling.",
    "The compass spins. A voice calls thy name.",
    "A brass tag names the bell's price: one summer.",
    "Thine echo goes home without thee. Rude.",
    "The smiths made bells, then melted their hammers.",
    "The soot holds a print of thy hand.",
    "Blue sparks climb up out of sight.",
    "This bell bears tomorrow's date. Forsooth!",
    "The choir hath held one note for a hundred years.",
    "Empty seat. The songbook hides a drawing of the inn.",
    "The note fades. Hark! Thou canst hear the town breathe.",
    "The last bell waits for the other nineteen. Take it home!",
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
