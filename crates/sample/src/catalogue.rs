use analytify_core::{Album, Art, Artist, ArtistRef, Date, Track};
use std::rc::Rc;

const ARTISTS: [(&str, &[&str]); 36] = [
    ("Mira Vale", &["Indie Pop", "Dream Pop"]),
    ("Kaspar Lenz", &["Singer-Songwriter"]),
    ("Neon Atlas", &["Synthwave", "Electronic"]),
    ("Die Halbinsel", &["Indie Rock", "Austropop"]),
    ("Tovah Reed", &["Soul", "R&B"]),
    ("Paper Harbour", &["Indie Folk"]),
    ("Juno Falk", &["Electronic", "House"]),
    ("Salon Mondän", &["Jazz", "Lounge"]),
    ("Ostwind Ensemble", &["Neoklassik"]),
    ("Lila Marković", &["Indie Pop"]),
    ("Glasshouse Kids", &["Indie Rock", "Post-Punk"]),
    ("Bruno & die Brücke", &["Austropop"]),
    ("Sable Moon", &["Dream Pop", "Shoegaze"]),
    ("Theo Winterberg", &["Neoklassik", "Ambient"]),
    ("Okay Tomorrow", &["Pop Punk"]),
    ("Ines Caldera", &["Latin Pop"]),
    ("Fjordlicht", &["Ambient"]),
    ("Marlowe Pike", &["Folk", "Singer-Songwriter"]),
    ("Kaffee Schwarz", &["Hip-Hop", "Jazz"]),
    ("Velvet Tramway", &["Funk", "Soul"]),
    ("Nora Quill", &["Indie Folk", "Singer-Songwriter"]),
    ("Zweite Heimat", &["Hip-Hop"]),
    ("Pilot Echo", &["Post-Punk"]),
    ("Aya Lindqvist", &["Pop", "Electronic"]),
    ("Rosa Beton", &["Techno", "Electronic"]),
    ("Low Tide Radio", &["Indie Rock"]),
    ("Emil Sommer", &["Pop"]),
    ("Copper Fields", &["Country", "Folk"]),
    ("Haus am See", &["House"]),
    ("Dahlia Stone", &["R&B", "Pop"]),
    ("Nachtbus N6", &["Techno"]),
    ("The Lanterns", &["Folk"]),
    ("Yuki Amsel", &["Pop", "City Pop"]),
    ("Grauer Kakadu", &[]),
    ("Mono Lake Club", &["Funk", "House"]),
    ("Elio Brandt", &[]),
];

const TITLES: [&str; 144] = [
    "Uferlicht",
    "Halbmond über Linz",
    "Paper Planes at Noon",
    "Leise Räume",
    "Silver Staircase",
    "Kein Netz",
    "Morning Static",
    "Sieben Brücken weiter",
    "Overgrown",
    "Zimmer mit Aussicht",
    "Low Ceiling",
    "Nach dem Regen",
    "Slow Elevator",
    "Hinter Glas",
    "Second Sun",
    "Fahrtwind",
    "Marble Teeth",
    "Bis es hell wird",
    "Garden State of Mind",
    "Wolkenkratzer",
    "Postcards I Kept",
    "Kaltes Wasser",
    "Orbit Me",
    "Unter Strom",
    "Window Seat",
    "Letzte Runde",
    "Tangerine Hour",
    "Zu früh, zu spät",
    "Salt on Everything",
    "Blaupause",
    "Hollow Drum",
    "Im Vorbeigehen",
    "Kitchen Light",
    "Endstation Sommer",
    "Ferris Wheel Heart",
    "Drei Akkorde",
    "Soft Machinery",
    "Wintergarten",
    "Better in the Dark",
    "Übermorgen",
    "Cassette Summer",
    "Stadt ohne Schlaf",
    "Loose Change",
    "Handschuhfach",
    "Aurora, Slowly",
    "Alles auf Anfang",
    "Borrowed Coat",
    "Nebelbank",
    "Tide Tables",
    "Freischwimmer",
    "Neon Orchard",
    "Zwischen den Jahren",
    "Quiet Riot Act",
    "Papierboot",
    "Hummingbird Season",
    "Gegenlicht",
    "Velvet Rope",
    "Nur ein Lied",
    "Passenger Side",
    "Sternwarte",
    "Rooftop Weather",
    "Vier Uhr früh",
    "Counting Trains",
    "Sonnenallee",
    "Half a Map",
    "Schattenspiel",
    "Golden Commute",
    "Donaukanal",
    "Ghost Notes",
    "Kopfkino",
    "Everything Bagel",
    "Rückspiegel",
    "Lighthouse Keeper",
    "Wellenbrecher",
    "Mint Condition",
    "Rote Ampel",
    "Snowglobe",
    "Heimweg",
    "Unsent",
    "Tausend Fenster",
    "Honeycomb",
    "Kreisverkehr",
    "Porch Song",
    "Federleicht",
    "Night Swim",
    "Schwarzes Gold",
    "Polaroid",
    "Treibholz",
    "Afterglow Avenue",
    "Windstill",
    "Trampoline",
    "Milchglas",
    "Copper Sky",
    "Wendekreis",
    "Slow Dance, Fast Car",
    "Hochhausblick",
    "Paper Moonlight",
    "Kleines Kino",
    "Wildflower Tax",
    "Dachboden",
    "Undertow",
    "Zeitlupe",
    "Birdsong FM",
    "Lichtjahre",
    "Radio Silence",
    "Feuerleiter",
    "Echo Park Bench",
    "Sommerloch",
    "Tiny Thunder",
    "Lieblingsfehler",
    "Glass Animals Dream",
    "Eisblumen",
    "June, Again",
    "Seiltänzer",
    "Backseat Philosophy",
    "Nordbahnhof",
    "Ink & Honey",
    "Schlaflied für Erwachsene",
    "Long Way Down",
    "Kirschblüten",
    "Moth to a Lamp",
    "Altbau",
    "Signal Lost",
    "Heute nicht",
    "Coastline",
    "Karussell",
    "Strawberry Static",
    "Museumsinsel",
    "Good Bad News",
    "Schneckenpost",
    "Velcro",
    "Tagebuch",
    "Fireflies, Inc.",
    "Bordsteinkante",
    "Clementine",
    "Fernweh",
    "Two Left Shoes",
    "Zugvögel",
    "Sugar Tax",
    "Morgenrot",
    "Parallel Lines Meet",
    "Zwei Drittel",
    "Bluebird Motel",
    "Ausklang",
];

pub struct Catalogue {
    pub artists: Vec<Rc<Artist>>,
    pub tracks: Vec<Rc<Track>>,
}

/// A repeatable number between 0 and 1.
pub fn noise(a: u32, b: u32) -> f64 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    f64::from(x) / f64::from(u32::MAX)
}

/// A repeatable whole number below `limit`.
pub fn pick(a: u32, b: u32, limit: usize) -> usize {
    ((noise(a, b) * limit as f64) as usize).min(limit - 1)
}

impl Catalogue {
    pub fn new() -> Self {
        let artists: Vec<_> = ARTISTS
            .iter()
            .enumerate()
            .map(|(i, (name, genres))| {
                Rc::new(Artist {
                    id: format!("artist-{i}"),
                    name: name.to_string(),
                    genres: Some(genres.iter().map(|g| g.to_string()).collect()),
                    art: Art::from_text(name),
                    url: None,
                })
            })
            .collect();
        let tracks = TITLES
            .iter()
            .enumerate()
            .map(|(i, title)| {
                // Four songs in a row in the list of one artist share an album.
                let main = i % artists.len();
                let round = i / artists.len();
                let album = &TITLES[main + round / 2 * 72];
                track(i, title, album, main, &artists)
            })
            .collect();
        Self { artists, tracks }
    }

    pub fn track(&self, title: &str) -> Rc<Track> {
        let found = self.tracks.iter().find(|t| t.title == title);
        found.expect("a song from the list above").clone()
    }

    /// Many more songs than any screen can show at once.
    pub fn archive(&self, count: usize) -> Vec<Rc<Track>> {
        const FIRST: [&str; 72] = [
            "Amber", "Arctic", "Autumn", "Blue", "Broken", "Bright", "Burning", "Calm", "Chrome",
            "Cobalt", "Cold", "Crimson", "Crystal", "Dancing", "Distant", "Dusty", "Early",
            "Electric", "Empty", "Endless", "Faded", "Falling", "First", "Floating", "Foreign",
            "Frozen", "Gentle", "Golden", "Green", "Hazy", "Heavy", "Hidden", "Hollow", "Humming",
            "Indigo", "Iron", "Ivory", "Lonely", "Long", "Lost", "Lucky", "Magnetic", "Midnight",
            "Misty", "Modern", "Northern", "Opal", "Open", "Orange", "Pale", "Paper", "Plastic",
            "Private", "Quiet", "Rainy", "Restless", "Rising", "Rusty", "Sacred", "Second",
            "Secret", "Silent", "Silver", "Simple", "Slow", "Soft", "Southern", "Stolen", "Sunday",
            "Velvet", "Wild", "Winter",
        ];
        const SECOND: [&str; 73] = [
            "Airport", "Alley", "Anthem", "Arcade", "Atlas", "Balcony", "Ballroom", "Bay",
            "Bicycle", "Bridge", "Cabin", "Canyon", "Carousel", "Cinema", "City", "Clock", "Cloud",
            "Coast", "Corner", "Desert", "Diary", "Door", "Dream", "Engine", "Feather", "Ferry",
            "Fever", "Field", "Forest", "Fountain", "Garden", "Ghost", "Harbour", "Highway",
            "Hotel", "Island", "Kingdom", "Kite", "Ladder", "Lake", "Letter", "Lights", "Machine",
            "Market", "Memory", "Mirror", "Morning", "Motel", "Mountain", "Museum", "Ocean",
            "Orchard", "Parade", "Park", "Piano", "Planet", "Radio", "Railway", "River", "Room",
            "Season", "Shadow", "Shore", "Signal", "Station", "Storm", "Street", "Theatre",
            "Tower", "Valley", "Weather", "Window", "Winds",
        ];
        (0..count.min(FIRST.len() * SECOND.len()))
            .map(|i| {
                let title = format!("{} {}", FIRST[i % FIRST.len()], SECOND[i % SECOND.len()]);
                let main = pick(i as u32, 90, self.artists.len());
                let album = SECOND[main * 2 % SECOND.len()];
                track(1000 + i, &title, album, main, &self.artists)
            })
            .collect()
    }
}

fn track(
    number: usize,
    title: &str,
    album: &str,
    main: usize,
    artists: &[Rc<Artist>],
) -> Rc<Track> {
    let n = number as u32;
    let credit = |i: usize| ArtistRef {
        id: artists[i].id.clone(),
        name: artists[i].name.clone(),
    };
    let mut credits = vec![credit(main)];
    if noise(n, 1) > 0.8 {
        let guest = pick(n, 2, artists.len());
        if guest != main {
            credits.push(credit(guest));
        }
    }
    let year = 1996 + pick(main as u32, album.len() as u32, 31) as i32;
    let released = Date::new(
        year.min(2025),
        pick(n, 3, 12) as u32 + 1,
        pick(n, 4, 28) as u32 + 1,
    );
    let artist = &artists[main].name;
    Rc::new(Track {
        id: format!("track-{number}"),
        title: title.to_string(),
        artists: credits,
        album: Rc::new(Album {
            id: format!("album-{main}-{album}"),
            title: album.to_string(),
            artist: artist.clone(),
            released: Some(released),
            total: Some(8 + pick(main as u32, 5, 7) as u32),
            art: Art::from_text(&format!("{artist}/{album}")),
            url: None,
        }),
        seconds: 128 + pick(n, 6, 210) as u32,
        explicit: noise(n, 7) > 0.86,
        url: None,
        isrc: None,
    })
}
