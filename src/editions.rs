//! The newsroom. Every edition is written on the spot, on the player's own device:
//! a story is put together from its desk's frames, sentences and closing lines, and
//! its words are drawn from that desk's word list. Nothing is ever fetched.
//!
//! In the text, `{a|b}` picks one, `{1:a|b}` picks one and remembers it, `{1}` says
//! it again, and `{day}`, `{town}` and `{num}` are filled in from the lists below.

use crate::puzzle::Rng;
use crate::secrets::SECRETS;

pub struct Desk {
    pub kickers: &'static [&'static str],
    pub bylines: &'static [&'static str],
    pub captions: &'static [&'static str],
    /// headline // opening
    pub frames: &'static [&'static str],
    pub middles: &'static [&'static str],
    pub closers: &'static [&'static str],
    /// The first 26 are the ones version 0.1 used, in its order: its saved games
    /// depend on them.
    pub words: &'static [&'static str],
}

pub struct Edition {
    pub kicker: String,
    pub headline: String,
    pub byline: String,
    pub caption: String,
    pub story: String,
}

const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const TOWNS: [&str; 12] =
    ["Millbrook", "Larkfield", "Saltby", "Northcote", "Appleton", "Fernley", "Oxbow", "Little Marsh", "Wickham", "Hollin Bridge", "Stoneleigh", "Quarry End"];
const NUMS: [&str; 10] = ["seven", "eight", "nine", "eleven", "twelve", "fourteen", "sixteen", "nineteen", "twenty-two", "thirty"];

struct Writer {
    rng: Rng,
    known: [String; 10],
}

impl Writer {
    fn pick<'a, T: ?Sized>(&mut self, v: &[&'a T]) -> &'a T {
        v[self.rng.below(v.len())]
    }

    fn write(&mut self, s: &str) -> String {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('{') {
            out.push_str(&rest[..i]);
            // the matching bracket (choices may hold another choice)
            let mut depth = 0;
            let end = rest[i..].char_indices().find_map(|(k, c)| {
                depth += (c == '{') as i32 - (c == '}') as i32;
                (depth == 0).then_some(i + k)
            });
            let end = end.expect("unclosed { in a story");
            let inner = &rest[i + 1..end];
            let slot = inner.bytes().next().filter(u8::is_ascii_digit).map(|d| (d - b'0') as usize);
            let said = match (inner, slot) {
                ("day", _) => self.pick(&DAYS).to_string(),
                ("town", _) => self.pick(&TOWNS).to_string(),
                ("num", _) => self.pick(&NUMS).to_string(),
                (_, Some(k)) if inner.len() == 1 => self.known[k].clone(),
                (_, Some(k)) if inner.as_bytes()[1] == b':' => {
                    let s = self.choose(&inner[2..]);
                    self.known[k] = s.clone();
                    s
                }
                _ => self.choose(inner),
            };
            out.push_str(&said);
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        // every sentence starts with a capital, whatever word was put there
        out.split(". ").map(capital).collect::<Vec<_>>().join(". ")
    }

    fn choose(&mut self, s: &str) -> String {
        let (mut depth, mut from, mut opts) = (0, 0, vec![]);
        for (i, c) in s.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                '|' if depth == 0 => {
                    opts.push(&s[from..i]);
                    from = i + 1;
                }
                _ => {}
            }
        }
        opts.push(&s[from..]);
        let o = self.pick(&opts);
        if o.contains('{') { self.write(o) } else { o.to_string() }
    }
}

fn capital(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn headline_case(s: &str) -> String {
    const SMALL: [&str; 13] = ["a", "an", "the", "of", "at", "in", "on", "to", "for", "and", "by", "as", "with"];
    s.split(' ').map(|w| if SMALL.contains(&w) { w.to_string() } else { capital(w) }).collect::<Vec<_>>().join(" ")
}

/// Write the front page for this seed: the same seed always gives the same page.
pub fn write(theme: usize, seed: u64) -> Edition {
    let d = &DESKS[theme];
    let mut w = Writer { rng: Rng::new(seed ^ 0x5EED_0F_1A7E), known: Default::default() };
    let frame = w.pick(d.frames);
    let (head, lead) = frame.split_once(" // ").expect("a frame needs a headline and an opening");
    let headline = headline_case(&w.write(head));
    let mut parts = vec![w.write(lead)];
    let mut mids = d.middles.to_vec();
    w.rng.shuffle(&mut mids);
    // enough to fill the column on a big screen; a small one sets less of it
    let mut len = parts[0].len();
    for m in mids {
        if len > 640 {
            break;
        }
        let s = w.write(m);
        len += s.len();
        parts.push(s);
    }
    let last = w.pick(d.closers);
    parts.push(w.write(last));
    let (k, b, c) = (w.pick(d.kickers), w.pick(d.bylines), w.pick(d.captions));
    Edition { kicker: k.into(), headline, byline: b.into(), caption: w.write(c), story: parts.join(" ") }
}

/// The words a new puzzle may use: the desk's list, resting any seen lately.
pub fn word_pool(theme: usize, recent: &[String], seed: u64) -> Vec<String> {
    let mut v: Vec<&str> = DESKS[theme].words.to_vec();
    Rng::new(seed ^ 0xB00C).shuffle(&mut v);
    // least recently used first, so nothing repeats until it must
    v.sort_by_key(|w| recent.iter().rposition(|r| r == w).map_or(0, |i| i + 1));
    v.into_iter().map(String::from).collect()
}

/// The missing words a new puzzle may hide, rested the same way.
pub fn secret_pool(theme: usize, recent: &[String], seed: u64) -> Vec<String> {
    let mut v: Vec<&str> = SECRETS[theme].iter().map(|s| s.0).collect();
    Rng::new(seed ^ 0x5EC7).shuffle(&mut v);
    v.sort_by_key(|w| recent.iter().rposition(|r| r == w).map_or(0, |i| i + 1));
    v.into_iter().map(String::from).collect()
}

pub const DESKS: [Desk; 8] = [
    // harbour
    Desk {
        kickers: &[
            "News from the harbour",
            "Shipping and tides",
            "The waterfront",
        ],
        bylines: &[
            "From our correspondent on the quay",
            "By our man in the oilskin coat",
            "By the shipping desk",
        ],
        captions: &[
            "The light at {1}, seen from the mail boat",
            "The lamp at {1}, on a clear evening",
            "{1} light, with a schooner going home",
        ],
        frames: &[
            "Lamp Burns All Night at {1:Gull Rock|Tern Point|Widow's Ledge|Cormorant Head|Saltby Rock} // The keeper of the {1} light has not slept since {day}, and says he has no plans to. Fog came down upon the bay at supper time and sat there like a cat upon a cushion, and {num} vessels were obliged to feel their way home by the lamp alone.",
            "{1:Gull Rock|Tern Point|Penny Shoal|Saltby Rock|Cormorant Head} Keeper {2:Wins Regatta by Accident|Teaches Seagull to Knock|Turns Down Quieter Job|Grows Tomatoes in Lamp Room} // The keeper of the {1} light surprised the whole harbour on {day}, himself included. He is a modest person and had to be asked {num} times before he would discuss it, by which time the tide had gone out and taken our reporter's hat.",
            "{2:Lost Schooner|Missing Rowing Boat|Mail Boat|Runaway Buoy} Turns Up at {1:Gull Rock|Tern Point|Penny Shoal|Widow's Ledge} // The harbour was puzzled on {day} when something long given up for lost came drifting in on the morning tide beneath the {1} light, quite undamaged and with a crab in charge. The harbour master has written it all down and underlined {num} words.",
        ],
        middles: &[
            "The mail boat's captain declared the beam as good as a hand upon the shoulder.",
            "Asked for his remarks, the keeper offered this paper a mug of tea and a biscuit, and went back up the stairs, of which there are {two hundred and six|one hundred and ninety|three hundred, less one}.",
            "The oysters were consulted and had nothing to add.",
            "A stiff breeze from the {west|north|east} carried off {num} hats, of which four have been returned.",
            "The foghorn was sounded twice, once on purpose.",
            "Fishermen report good {herring|mackerel|cod} beyond the bar and one lobster of strong opinions.",
            "The jetty has been painted again and will be dry, it is hoped, by {day}.",
            "A pelican, not native to these waters, has taken a room above the chandler's.",
            "The ferry ran {early|late|sideways}, for which the company apologises.",
            "Children on the wharf counted the flashes and made it {num}.",
        ],
        closers: &[
            "The harbour board will vote on {day} whether to buy him a better chair.",
            "High water tomorrow is at {six|seven|eight}, or thereabouts.",
            "The light will be lit again tonight, as usual, and visitors may wave.",
            "Anybody missing an anchor should apply at the harbour office.",
        ],
        words: &[
            "LIGHTHOUSE", "HARBOUR", "ANCHOR", "SAILOR", "BEACON", "TIDE", "SCHOONER", "LANTERN", "KEEPER", "CAPTAIN", "SEAGULL", "COMPASS",
            "RUDDER", "MAST", "VOYAGE", "JETTY", "LOBSTER", "FOGHORN", "WHARF", "BREEZE", "OYSTER", "HORIZON", "DRIFTWOOD", "PELICAN",
            "ROPE", "GALLEY", "PORTHOLE", "BUOY", "DOLPHIN", "TRAWLER", "MARINER", "HARPOON", "BARNACLE", "SEAWEED", "ISLAND", "LAGOON",
            "CURRENT", "SHIPWRECK", "MERMAID", "FERRY", "CANOE", "PADDLE", "SHORELINE", "CRAB", "STARBOARD", "HAMMOCK", "SEASHELL", "SAND",
            "MACKEREL", "HERRING", "TURTLE", "WALRUS", "PENGUIN", "KAYAK", "SPYGLASS", "GANGPLANK", "TUGBOAT", "SANDBAR", "WHIRLPOOL",
            "SEAHORSE", "OCTOPUS", "CUTLASS",
            // little ones, to fill the corners
            "GULL", "DOCK", "DECK", "HULL", "KNOT", "WAVE", "SAIL", "OARS", "REEF", "SURF", "CREW", "SHIP",
            "COVE", "PIER", "CLAM", "KELP", "PRAWN", "CABIN",
        ],
    },
    // railway
    Desk {
        kickers: &[
            "The railways",
            "On the line",
            "News of the engines",
        ],
        bylines: &[
            "By our man in the dining car",
            "By our correspondent on platform two",
            "By the railway editor",
        ],
        captions: &[
            "Engine No. {1} takes on steam for the grade",
            "Engine No. {1}, with steam up",
            "No. {1}, photographed by nobody, so drawn",
        ],
        frames: &[
            "Night Express Beats the Clock // Engine No. {1:9|12|27|31|44} drew into the terminus at one minute to six on {day}, and the station clock, which has never before been beaten, was seen to blush. The driver puts the run down to dry rails, good coal and a fireman who sings.",
            "Engine No. {1:9|12|27|31|44} {2:Stops for Duck|Arrives Before It Left|Takes Wrong Turn, Finds Seaside|Pulls Entire Circus} // The passengers of the {day} express will not soon forget it. Engine No. {1}, a steady machine of good character, did on that day what no engine on this line has done before, and the company has asked for it not to become a habit. {num} passengers have already asked to go again.",
            "{town} Junction {2:Gets Second Platform|Loses Its Whistle|Holds Dance on Platform Two|Finds Umbrella, Then {num} More} // There was excitement on the line on {day}, when Engine No. {1:9|12|27|31|44} came round the bend to find half the county waiting with lamps and sandwiches. The station master wore his good cap. The train was held for four minutes so that everybody could finish being astonished.",
        ],
        middles: &[
            "Passengers report that the soup stayed in its bowls through every curve but one.",
            "At {town} Junction a crowd had gathered with lamps to see the train go by, and saw it for very nearly four seconds.",
            "The company will now print a new timetable, the old one being too slow for the facts.",
            "A spokesman says the whistle may be heard in {two|three|four} counties, and that letters on the subject should be addressed to somebody else.",
            "A trunk marked for {town} was delivered to {town}, and has asked to stay.",
            "The guard waved his flag with what witnesses called flair.",
            "The ticket inspector found {num} tickets and one love letter, which he returned.",
            "The tunnel was reported to be dark, as before.",
            "The dining car served {trout|mutton|pie} until it ran out of peas.",
            "The fireman burned a ton of coal and, by mistake, {a chair|a hat box|the crossword}.",
        ],
        closers: &[
            "The down train leaves tonight at eight, and will not wait.",
            "The porter would like his whistle back.",
            "Passengers are reminded that the window is not a door.",
            "The driver has gone home to bed and may not be whistled at.",
        ],
        words: &[
            "LOCOMOTIVE", "WHISTLE", "STATION", "ENGINE", "PLATFORM", "TUNNEL", "SIGNAL", "CARRIAGE", "TICKET", "BOILER", "STEAM", "PORTER",
            "JUNCTION", "FREIGHT", "COAL", "TRESTLE", "LUGGAGE", "EXPRESS", "FIREMAN", "BRIDGE", "TIMETABLE", "PISTON", "RAILS", "CABOOSE",
            "DEPOT", "SLEEPER", "CONDUCTOR", "RAILWAY", "FUNNEL", "FURNACE", "SIDING", "CROSSING", "TERMINUS", "TENDER", "COUPLING",
            "BUFFER", "WAGON", "TRAVELLER", "SUITCASE", "DEPARTURE", "ARRIVAL", "LANTERN", "VIADUCT", "GUARD", "SMOKE", "CINDERS", "AXLE",
            "BRAKES", "THROTTLE", "TRACKS", "COMMUTER", "LEVER", "INSPECTOR", "COMPARTMENT", "TRUNK", "SCHEDULE", "CORRIDOR", "SHOVEL",
            "SWITCHMAN", "MAILBAG", "WAITER", "STOKER",
            // little ones, to fill the corners
            "RAIL", "SEAT", "TRAM", "LINE", "SIGN", "BELL", "SPUR", "GATE", "FARE", "CREW", "PASS", "SOOT",
            "VALVE", "GAUGE", "LAMP", "BOLT", "RIVET", "BENCH",
        ],
    },
    // heavens
    Desk {
        kickers: &[
            "The heavens",
            "Notes on the night sky",
            "From the observatory",
        ],
        bylines: &[
            "By our observer on the hill",
            "By the astronomical desk",
            "By our correspondent with the stiff neck",
        ],
        captions: &[
            "The Moon over the {1} Observatory, at midnight",
            "The {1} Observatory, on a fine night",
            "The dome at {1}, with a comet passing",
        ],
        frames: &[
            "Astronomer Finds Moon Exactly Where {2:He|She} Left It // After {num} nights of cloud, the sky above the {1:Hill|Larkfield|Northcote|Beacon Down} Observatory cleared on {day}, and the whole staff ran up the stairs at once. The Moon was found to be in good order, and round.",
            "New Comet {2:Named After Cook|Mistaken for Lamp|Arrives Early, Apologises|Seen by Man Looking for Cat} // A comet that is in none of the books was seen from the {1:Hill|Larkfield|Northcote|Beacon Down} Observatory on {day}, going at a great rate and in no particular hurry. It has a handsome tail and will be visible to anybody with a clear sky, a warm coat and {num} minutes to spare.",
            "{1:Hill|Larkfield|Northcote|Beacon Down} Telescope {2:Pointed at Neighbour|Finds Extra Star|Cleaned at Last|Too Good, Say Neighbours} // There was a stir at the {1} Observatory on {day} after the great telescope was turned a little further round than usual. The staff have counted the sky again from the beginning and are now {num} ahead.",
        ],
        middles: &[
            "Saturn has kept its rings.",
            "The chief astronomer spoke warmly of the new lens, which took two years to grind and one afternoon to carry up the hill, with everybody holding their breath.",
            "Mars was red, as advertised.",
            "Members of the public may look through the telescope on {day}, weather permitting, and are asked to touch nothing made of brass.",
            "A shooting star was seen at {ten|eleven|midnight} and {num} wishes were made upon it, all confidential.",
            "The Milky Way was admired by everybody but the milkman, who is tired.",
            "Jupiter was observed with {four|five|six} moons, which seems plenty.",
            "The night watchman saw it first, but was told to put it in writing.",
            "An owl on the dome was mistaken for a new constellation, and has been named.",
            "The charts have been corrected in pencil, in case.",
        ],
        closers: &[
            "Readers are asked to refrain from wishing upon anything still under study.",
            "The Moon will be back tomorrow, slightly thinner.",
            "Bring a coat.",
            "The sky will be open again tonight, free of charge.",
        ],
        words: &[
            "TELESCOPE", "COMET", "ECLIPSE", "PLANET", "SATURN", "ORBIT", "GALAXY", "CRATER", "METEOR", "NEBULA", "JUPITER", "MIDNIGHT",
            "STARLIGHT", "LUNAR", "ZODIAC", "MERCURY", "TWILIGHT", "AURORA", "SOLSTICE", "VENUS", "COSMOS", "NEPTUNE", "EQUINOX", "GRAVITY",
            "PULSAR", "ZENITH", "STARDUST", "UNIVERSE", "MOONBEAM", "SUNSPOT", "ORION", "ASTEROID", "SATELLITE", "PLUTO", "URANUS",
            "COSMIC", "ROCKET", "CELESTIAL", "OBSERVE", "HEAVENS", "DARKNESS", "POLARIS", "GEMINI", "TAURUS", "SCORPIO", "PEGASUS", "LIBRA",
            "AQUARIUS", "CRESCENT", "DAYBREAK", "SUNRISE", "SUNSET", "SKYLIGHT", "STARGAZER", "SUPERNOVA", "QUASAR", "LENS", "DOME",
            "MIRROR", "SEXTANT", "ALMANAC", "HALO",
            // little ones, to fill the corners
            "STAR", "MOON", "MARS", "RING", "NOVA", "DUSK", "DAWN", "GLOW", "BEAM", "LYRA", "VEGA", "SPIN",
            "VOID", "TIDE", "ARIES", "SOLAR", "NIGHT", "PHASE",
        ],
    },
    // garden
    Desk {
        kickers: &[
            "Home and garden",
            "The county show",
            "Among the flower beds",
        ],
        bylines: &[
            "By the gardening editor",
            "By our correspondent in the potting shed",
            "By our judge of marrows",
        ],
        captions: &[
            "The bloom in question, drawn from a stepladder",
            "The sunflower of {1}, with bee",
            "The pride of {1}, at midday",
        ],
        frames: &[
            "Giant Sunflower Peers Over Wall // A sunflower on {1:Orchard Lane|Mill Street|Chapel Row|Tanner's Hill|Bell Lane} has grown so tall that it now looks into the garden next door, and the neighbours say it has very good manners. Its owner planted a single seed in April and gave it rain water, kind words and the bath mat on cold nights.",
            "{1:Orchard Lane|Mill Street|Chapel Row|Bell Lane} Sunflower {2:Beats Vicar's|Wins Every Prize|Taller Than Mayor|Stops Traffic} // There was only one flower worth discussing at the show on {day}, and it had to be brought in lying down. It was grown at {1} from a seed found in a coat pocket, and stands {eleven|twelve|thirteen} feet from boot to bonnet.",
            "Bees {2:Form Orderly Queue|Vote for Sunflower|Refuse to Go Home|Ask for Longer Summer} at {1:Orchard Lane|Mill Street|Chapel Row|Bell Lane} // Passers-by were surprised on {day} by a line of some {num} bees waiting patiently at a garden wall. The cause was a single sunflower, very large and very yellow, whose owner says it is only a matter of soil and not going away in August.",
        ],
        middles: &[
            "By July it had passed the gutter.",
            "Judges from the county show arrived on {day} with a tape measure and went home for a longer one.",
            "Asked for the secret, the gardener recommended patience and compost.",
            "The roses are said to be sulking.",
            "A wheelbarrow was admired by {num} people, and is not for sale.",
            "The marrow at number {num} is also doing well, but nobody has asked.",
            "The hedge has been cut into the shape of a {hen|teapot|bishop}, on purpose.",
            "Slugs were seen on {day} and spoken to firmly.",
            "A scarecrow won {second|third} prize in the fancy hat class.",
            "The greenhouse now has all its windows, the cricket season being over.",
            "A light shower on {day} was warmly received.",
        ],
        closers: &[
            "Seeds will be shared with any reader who brings an envelope.",
            "Visitors are welcome, but should mind the lettuces.",
            "The ladder must be back by {day}.",
            "The bees may be seen daily until dusk.",
        ],
        words: &[
            "SUNFLOWER", "ORCHARD", "BLOSSOM", "TROWEL", "COMPOST", "HONEYBEE", "TRELLIS", "LAVENDER", "PETAL", "MARIGOLD", "ROSEMARY",
            "SEEDLING", "HEDGE", "TULIP", "VIOLET", "BUTTERFLY", "GREENHOUSE", "THYME", "WHEELBARROW", "DAISY", "FOXGLOVE", "POLLEN",
            "MEADOW", "PEONY", "RAKE", "SPADE", "GARDENER", "WATERING", "DAFFODIL", "SNOWDROP", "CROCUS", "LILAC", "JASMINE", "HYDRANGEA",
            "PRIMROSE", "BUTTERCUP", "DANDELION", "LADYBIRD", "EARTHWORM", "SCARECROW", "VEGETABLE", "PUMPKIN", "CARROT", "RADISH",
            "LETTUCE", "CABBAGE", "CUCUMBER", "RHUBARB", "PARSLEY", "BASIL", "MINT", "SAGE", "ACORN", "SHOVEL", "ROBIN", "SPARROW",
            "HARVEST", "FERN", "FLOWERPOT", "GERANIUM", "BEGONIA", "SNAIL",
            // little ones, to fill the corners
            "ROSE", "LILY", "IRIS", "SEED", "SOIL", "WEED", "POND", "LEAF", "STEM", "VINE", "MOSS", "PEAR",
            "PLUM", "BEAN", "ROOT", "HERB", "PATH", "SHED",
        ],
    },
    // balloon
    Desk {
        kickers: &[
            "Adventures in the air",
            "The balloon meeting",
            "News from above",
        ],
        bylines: &[
            "By our correspondent aloft",
            "By our reporter on the end of the rope",
            "By the aeronautical editor",
        ],
        captions: &[
            "The balloon above the valley, shortly before lunch",
            "The balloon over {town}, going well",
            "A fair wind over the hills, on {day}",
        ],
        frames: &[
            "Balloonist Lands in {1:Wedding|Cricket Match|School Picnic|Brass Band Concert}, Stays for Cake // A balloon that left the fairground at ten on {day} came down at noon in the very middle of somebody else's afternoon, missing the cake by a yard and the vicar by rather less. The pilot apologised, removed {2:his|her} goggles and was given a chair.",
            "Balloon {1:Crosses Valley Backwards|Follows Goose to Seaside|Borrowed by Wind|Reaches {town} Before Train} // A balloon went up from the fairground on {day} with one pilot, one basket and no very firm plan, and has done what no balloon in the county had done before. The wind was light, the view was splendid and the sandwiches lasted {num} miles.",
            "Whole of {1:Millbrook|Larkfield|Saltby|Northcote} Goes Up in Balloon, One at a Time // There was a queue around the green at {1} on {day}, when a visiting pilot offered to show everybody their own roof. By tea time {num} people had been up, and most of them had something to say about the state of the gutters.",
        ],
        middles: &[
            "The pilot had meant to cross the valley, but the wind had other engagements.",
            "Several persons were taken up on a rope to admire the view, among them an aunt who had to be asked twice to come down.",
            "The balloon was packed up at dusk and sent home by cart.",
            "A cow at {town} looked up, thought about it, and went on with her lunch.",
            "Ballast was let go over {town}, and an umbrella was opened below.",
            "The altitude was {a thousand feet|two thousand feet|higher than the steeple}, or as near as could be judged by leaning out.",
            "The clouds were found to be damp.",
            "A small boy has offered to hold the rope next time, for a fee.",
            "The basket was made in {town}, and holds two people or one tuba.",
            "{num} postcards were dropped from the basket, and all but one have been answered.",
        ],
        closers: &[
            "The pilot will try again next week, and has asked for a list of weddings.",
            "Flights will go on until the wind changes.",
            "Hats should be held on to until {day}.",
            "The balloon may be seen on the green, lying down.",
        ],
        words: &[
            "BALLOON", "BASKET", "PILOT", "ALTITUDE", "BALLAST", "CLOUDS", "AVIATOR", "GOGGLES", "DESCENT", "VALLEY", "AIRSHIP",
            "PROPELLER", "SILK", "GONDOLA", "PARACHUTE", "WINDSOCK", "BIPLANE", "ZEPPELIN", "HANGAR", "FLIGHT", "THERMAL", "GLIDER",
            "COCKPIT", "TAILWIND", "LANDING", "SKYWARD", "FEATHER", "SOARING", "ASCENT", "AIRFIELD", "AEROPLANE", "RUNWAY", "COMPASS",
            "TURBULENCE", "BREEZE", "HELIUM", "BURNER", "ROPES", "HORIZON", "SWALLOW", "FALCON", "EAGLE", "KITE", "ALBATROSS", "WINGSPAN",
            "NAVIGATE", "LOOKOUT", "ADVENTURE", "HEADWIND", "WEATHER", "RAINBOW", "THUNDER", "SUNSHINE", "PASSENGER", "JOURNEY", "SANDBAGS",
            "STEEPLE", "MEADOW", "VOLCANO", "DRIFTING", "HOVER", "TETHER",
            // little ones, to fill the corners
            "WIND", "WING", "SOAR", "GUST", "TAIL", "NOSE", "LIFT", "LOOP", "DIVE", "NEST", "SWAN", "HAWK",
            "STORK", "HERON", "RADAR", "DRAG", "GALE", "MIST",
        ],
    },
    // mountain
    Desk {
        kickers: &[
            "The expedition",
            "News from the high camp",
            "In the mountains",
        ],
        bylines: &[
            "By runner from the high camp",
            "By our correspondent on the glacier",
            "By our reporter, who is cold",
        ],
        captions: &[
            "The north face at first light, from the lower camp",
            "The peak, seen from the tent on {day}",
            "Fine weather over the lower camp",
        ],
        frames: &[
            "Summit Reached; {1:Sandwiches|Flag|Camera|Mittens} Forgotten // Word has come down from the high camp that the north face was climbed on {day}, in fine weather. The party of {five|six|seven} set out by lantern at three in the morning and stood upon the top at eleven, where it was found that something important had been left on a rock at the bottom.",
            "{1:Goat|Postman|Piano|Village Baker} Found at Summit // The climbers who reached the top of the north face on {day} had expected to be the first, and were not. They were greeted politely, shown the view and asked whether they had come far. The leader has written {num} pages on the matter and torn up most of them.",
            "Expedition {1:Stops for Tea|Loses Way, Finds Hotel|Turns Back for Hat|Snowed In, Learns to Knit} // News of the mountain party came down by runner on {day}. All are well, warm and slightly bored. They have been {num} days upon the glacier and report that it is moving, though not so fast as to be a worry.",
        ],
        middles: &[
            "They shook hands, sang one verse and turned round.",
            "The guide reports firm snow, a clear view of four countries and one goat, who seemed surprised.",
            "A small flag was left upon the summit, together with a glove, though not on purpose.",
            "The echo was tried and found to be in good working order.",
            "The tent blew away on {day} and was back by supper.",
            "Breakfast was porridge, as was lunch.",
            "A snowman was built at the high camp and has been given a vote.",
            "The rope held, for which the ropemaker of {town} has been thanked.",
            "The crevasse was crossed by all but one hat.",
            "The thermometer read so low that nobody liked to say.",
            "The mule carried {num} blankets and a grudge.",
        ],
        closers: &[
            "The climbers will rest a week in the village, whose baker has been warned to expect them.",
            "Relief socks are on their way.",
            "The mountain is still there, and is expected to stay.",
            "The party hopes to be home by {day}.",
        ],
        words: &[
            "SUMMIT", "GLACIER", "AVALANCHE", "SHERPA", "BLIZZARD", "LANTERN", "RUCKSACK", "CREVASSE", "EXPLORER", "SNOWSHOE", "ICICLE",
            "RIDGE", "ALPINE", "CAMPFIRE", "MOUNTAIN", "BOULDER", "PINNACLE", "CLIMBER", "FROST", "GUIDE", "MITTENS", "PLATEAU", "SLEDGE",
            "CANYON", "TENT", "ECHO", "SNOWFLAKE", "PEAK", "CAVERN", "GOGGLES", "HELMET", "CARABINER", "FOOTHOLD", "BOOTS", "COMPASS",
            "TIMBER", "PINECONE", "EAGLE", "MARMOT", "CHALET", "VILLAGE", "WATERFALL", "SNOWBALL", "THERMOS", "BLANKET", "PORRIDGE",
            "HIKING", "TREKKING", "ASCENT", "EXPEDITION", "PICKAXE", "SNOWDRIFT", "TOBOGGAN", "ICEBERG", "MORAINE", "TUNDRA", "WILDERNESS",
            "SCARF", "WOLF", "BADGER", "RESCUE", "SUNRISE",
            // little ones, to fill the corners
            "SNOW", "HILL", "PINE", "CAVE", "ROPE", "ROCK", "GOAT", "TRAIL", "SLOPE", "LEDGE", "MIST", "BEAR",
            "CRAG", "PASS", "STONE", "LAKE", "FLASK", "SLEET",
        ],
    },
    // city
    Desk {
        kickers: &[
            "The city",
            "About town",
            "City notes",
        ],
        bylines: &[
            "By our city reporter",
            "By our man on the corner",
            "By the late desk",
        ],
        captions: &[
            "The skyline from the river, on {day} night",
            "The bridge from the far bank, with the lamps lit",
            "The city, which does not go to bed",
        ],
        frames: &[
            "New {1:River|Harbour|Union|Lantern} Bridge Opens; Everybody Crosses Twice // The new bridge was opened on {day} evening by the mayor, a brass band and a small dog who got there first. By midnight some {forty|thirty|fifty} thousand persons had crossed it, and most of them had crossed it back again, there being nothing in particular to do upon the other side.",
            "{1:River|Harbour|Union|Lantern} Bridge Lamps {2:Lit by Cat|Outshine Moon|Spell Rude Word|Go Out for Love} // The whole city was at its windows on {day}, looking at the bridge. The lamps had never done such a thing before. The electrical department, which has {num} men and one ladder, promises a full report and has asked to borrow another ladder.",
            "Pigeon {2:Elected to Council|Delays Opera|Rides {1:River|Harbour|Union|Lantern} Bridge Tram|Returns Mayor's Hat} // A pigeon well known in the district became better known on {day}. Witnesses say it behaved with dignity throughout. The traffic was stopped for {num} minutes and nobody minded very much, which is believed to be a record for this city.",
        ],
        middles: &[
            "The lamps were lit at eight to loud applause.",
            "The engineer, who has spent six years being asked when it would be ready, was carried home upon the shoulders of his riveters.",
            "Ferrymen are taking the news calmly, and point out that a bridge cannot tell a joke.",
            "Office workers in the tall buildings kept their windows burning late so that the river might have something to reflect.",
            "The elevator at the {Grand|Royal|Union} Hotel stopped between floors on {day}, and a friendship was formed.",
            "A taxicab was found parked in the fountain.",
            "The theatre was full, and {num} people stood.",
            "The newsboys sold out by noon and began on yesterday's.",
            "The trolley bell has been tuned to a pleasant {B flat|C|F sharp}.",
            "A saxophone was heard on {day} night until somebody opened a window and asked for another.",
        ],
        closers: &[
            "The mayor has gone home to look for his speech.",
            "The city will be open again tomorrow.",
            "The band may be hired by the hour.",
            "The dog has declined to comment.",
        ],
        words: &[
            "SKYLINE", "BRIDGE", "AVENUE", "TAXICAB", "THEATRE", "LAMPPOST", "SUBWAY", "TOWER", "NEWSSTAND", "ELEVATOR", "TROLLEY",
            "MARKET", "FOUNTAIN", "JAZZ", "PAVEMENT", "BAKERY", "CROWD", "MUSEUM", "PIGEON", "ROOFTOP", "BOULEVARD", "TELEGRAM", "STEEPLE",
            "FERRY", "MAYOR", "NEON", "SIDEWALK", "STREETLAMP", "CATHEDRAL", "TRAMWAY", "RIVERSIDE", "HOTEL", "CINEMA", "ORCHESTRA",
            "GALLERY", "LIBRARY", "NEWSPAPER", "REPORTER", "DETECTIVE", "BANKER", "BARBER", "FLORIST", "ALLEYWAY", "SKYSCRAPER", "PLAZA",
            "PARADE", "TRUMPET", "SAXOPHONE", "SPOTLIGHT", "NIGHTFALL", "CROSSWALK", "DELIVERY", "BICYCLE", "TENEMENT", "WAREHOUSE",
            "DOORMAN", "STAIRWELL", "CHIMNEY", "BUSKER", "CAFE", "POSTBOX", "TICKETS",
            // little ones, to fill the corners
            "SHOP", "PARK", "LAMP", "TRAM", "ROAD", "LANE", "CLUB", "FLAT", "DOOR", "SIGN", "BELL", "CURB",
            "ARCH", "LIFT", "DOME", "CLOCK", "HORN", "STREET",
        ],
    },
    // tea
    Desk {
        kickers: &[
            "At the tea table",
            "The kitchen page",
            "Cups and saucers",
        ],
        bylines: &[
            "By the kitchen correspondent",
            "By our taster at large",
            "By the editor of biscuits",
        ],
        captions: &[
            "The cup, moments before it was enjoyed",
            "The very cup, with steam",
            "A cup of the usual, at {1}",
        ],
        frames: &[
            "Perfect Cup of Tea Achieved at Last // The perfect cup of tea was made on {day} at a quarter past four, in a kitchen on {1:Chapel Street|Mill Street|Bell Lane|Tanner's Hill}, and there were {two|three|four} witnesses. The pot had been warmed, the leaves were counted by eye and nobody spoke while it stood.",
            "{1:Chapel Street|Mill Street|Bell Lane|Tanner's Hill} Tea Room {2:Runs Out of Scones|Bans Dunking|Serves Its Millionth Cup|Divided Over Jam} // Feelings ran high at the tea room on {1} on {day}, and {num} spoons were put down at once. Order was restored by a waitress with a tray and a look. The proprietor says that it will not happen again before {day}.",
            "Biscuit {2:Survives Third Dunk|Breaks, Silence Observed|Named Best in County|Larger Than Saucer} // A plain biscuit made history on {day} at a kitchen table on {1:Chapel Street|Mill Street|Bell Lane|Tanner's Hill}. It was baked in the ordinary way from an ordinary tin, and nothing about it had suggested greatness. {num} people now say they were in the room.",
        ],
        middles: &[
            "Those present describe a colour like a good violin.",
            "The matter of whether the milk goes in first has been referred to a committee, which has already broken into two committees.",
            "Attempts to repeat the result on {day} were spoiled by conversation.",
            "The kettle has been with the family for {num} years and sings in {G|D|tune}.",
            "A sugar lump rolled under the dresser and has been given up.",
            "The marmalade was passed to the left, as is proper.",
            "The cat was offered cream and accepted on behalf of all cats.",
            "The tea cosy, in the shape of a {hen|cottage|bishop}, was much praised.",
            "A teaspoon is missing, and everybody has been asked nicely.",
            "The scones rose, and so did the guests.",
        ],
        closers: &[
            "The cup itself has been washed, dried and put on a high shelf out of respect.",
            "There is more in the pot.",
            "The recipe is a secret and is written on the back of the door.",
            "Tea will be served again tomorrow at four.",
        ],
        words: &[
            "TEAPOT", "SAUCER", "BISCUIT", "KETTLE", "MARMALADE", "SUGAR", "CRUMPET", "HONEY", "TEASPOON", "NAPKIN", "CINNAMON", "SCONE",
            "LEMON", "PORCELAIN", "BUTTER", "GINGER", "CUSTARD", "PANTRY", "VANILLA", "WAFFLE", "CREAM", "TOAST", "RASPBERRY", "DOILY",
            "PASTRY", "NUTMEG", "COOKIE", "MUFFIN", "CRUMBS", "TRAY", "STRAWBERRY", "PANCAKE", "SYRUP", "CHOCOLATE", "ALMOND", "WALNUT",
            "SULTANA", "GINGERBREAD", "SPONGE", "ICING", "CUPCAKE", "RECIPE", "APRON", "OVEN", "WHISK", "SPOONFUL", "PITCHER", "TEACUP",
            "STRAINER", "SPICE", "BREAKFAST", "CHAMOMILE", "EARTHENWARE", "COCOA", "MERINGUE", "FLAPJACK", "TRIFLE", "JELLY", "PUDDING",
            "BLUEBERRY", "CARAMEL", "TABLECLOTH",
            // little ones, to fill the corners
            "CAKE", "MILK", "PLATE", "SPOON", "BREW", "MINT", "PEEL", "DATE", "FORK", "BOWL", "LOAF", "TART",
            "LEAF", "LUMP", "STEAM", "STIR", "SALT", "PLUM",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn stories_read_cleanly_and_vary() {
        for t in 0..DESKS.len() {
            let mut seen = HashSet::new();
            for seed in 0..400 {
                let e = write(t, seed);
                for s in [&e.kicker, &e.headline, &e.byline, &e.caption, &e.story] {
                    assert!(!s.is_empty() && !s.contains(['{', '}', '|']) && !s.contains("  ") && !s.contains("//"), "{s}");
                    assert!(s.is_ascii() && !s.starts_with([' ', ',']) && !s.contains("of  "), "{s}");
                }
                assert!((600..1100).contains(&e.story.len()), "{} letters: {}", e.story.len(), e.story);
                assert!(e.headline.len() < 62, "{}", e.headline);
                assert!(e.caption.len() > 12 && !e.caption.contains("at ,"), "{}", e.caption);
                assert_eq!(e.story, write(t, seed).story);
                seen.insert(e.story);
            }
            assert!(seen.len() > 395, "desk {t} repeats itself: {}", seen.len());
        }
    }

    #[test]
    fn word_lists_are_sound() {
        for d in &DESKS {
            assert!(d.words.len() >= 74, "{}", d.words.len());
            assert_eq!(d.words.iter().collect::<HashSet<_>>().len(), d.words.len());
            assert!(d.words.iter().all(|w| (4..=12).contains(&w.len()) && w.bytes().all(|c| c.is_ascii_uppercase())));
        }
    }

    #[test]
    fn missing_words_are_sound() {
        for (d, s) in DESKS.iter().zip(&SECRETS) {
            assert_eq!(s.iter().map(|s| s.0).collect::<HashSet<_>>().len(), s.len());
            for (w, hint) in s.iter() {
                assert!((5..=10).contains(&w.len()) && w.bytes().all(|c| c.is_ascii_uppercase()) && !d.words.contains(w), "{w}");
                assert!((8..=58).contains(&hint.len()) && hint.is_ascii() && !hint.to_uppercase().contains(w), "{w}: {hint}");
            }
            for lens in [5..=7, 7..=9, 8..=10] {
                assert!(s.iter().filter(|s| lens.contains(&s.0.len())).count() >= 7);
            }
        }
    }

    #[test]
    fn recent_words_rest() {
        let recent: Vec<String> = DESKS[0].words[..20].iter().map(|s| s.to_string()).collect();
        let pool = word_pool(0, &recent, 5);
        assert!(pool.len() == DESKS[0].words.len() && pool[..40].iter().all(|w| !recent.contains(w)));
    }
}
