//! The word lists. Every puzzle is made on the spot, on the player's own device, from
//! the words of one theme. Nothing is ever fetched.

use crate::puzzle::Rng;
use crate::secrets::SECRETS;

/// One theme.
pub struct Desk {
    /// The first 26 are the ones version 0.1 used, in its order: its saved games
    /// depend on them.
    pub words: &'static [&'static str],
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
