//! The stories. Each one brings a headline, an article, an engraving and its words.

pub struct Edition {
    pub kicker: &'static str,
    pub headline: &'static str,
    pub byline: &'static str,
    pub caption: &'static str,
    pub story: &'static str,
    pub words: &'static [&'static str],
}

pub const EDITIONS: [Edition; 8] = [
    Edition {
        kicker: "News from the harbour",
        headline: "Lamp Burns All Night at Gull Rock",
        byline: "From our correspondent on the quay",
        caption: "The light at Gull Rock, seen from the mail boat",
        story: "The keeper of the Gull Rock light has not slept since Tuesday, and says he has no plans to. Fog came down upon the bay at supper time and sat there like a cat upon a cushion, and eleven vessels were obliged to feel their way home by the lamp alone. All are now safe at their moorings. The last to arrive was the mail boat, whose captain declared the beam as good as a hand upon the shoulder. The keeper, asked for his remarks, offered this paper a mug of tea and a biscuit, and went back up the stairs, of which there are two hundred and six. The harbour board will vote on Friday whether to buy him a better chair.",
        words: &["LIGHTHOUSE", "HARBOUR", "ANCHOR", "SAILOR", "BEACON", "TIDE", "SCHOONER", "LANTERN", "KEEPER", "CAPTAIN", "SEAGULL", "COMPASS", "RUDDER", "MAST", "VOYAGE", "JETTY", "LOBSTER", "FOGHORN", "WHARF", "BREEZE", "OYSTER", "HORIZON", "DRIFTWOOD", "PELICAN", "ROPE", "GALLEY"],
    },
    Edition {
        kicker: "The railways",
        headline: "Night Express Beats the Clock",
        byline: "By our man in the dining car",
        caption: "Engine No. 9 takes on steam for the grade",
        story: "Engine No. 9 drew into the terminus at one minute to six this morning, and the station clock, which has never before been beaten, was seen to blush. The driver puts the run down to dry rails, good coal and a fireman who sings. Passengers report that the soup stayed in its bowls through every curve but one. At Millbrook Junction a crowd had gathered with lamps to see the train go by, and saw it for very nearly four seconds. The company will now print a new timetable, the old one being too slow for the facts. A spokesman says the whistle may be heard in three counties, and that letters on the subject should be addressed to somebody else.",
        words: &["LOCOMOTIVE", "WHISTLE", "STATION", "ENGINE", "PLATFORM", "TUNNEL", "SIGNAL", "CARRIAGE", "TICKET", "BOILER", "STEAM", "PORTER", "JUNCTION", "FREIGHT", "COAL", "TRESTLE", "LUGGAGE", "EXPRESS", "FIREMAN", "BRIDGE", "TIMETABLE", "PISTON", "RAILS", "CABOOSE", "DEPOT", "SLEEPER"],
    },
    Edition {
        kicker: "The heavens",
        headline: "Astronomer Finds Moon Exactly Where He Left It",
        byline: "By our observer on the hill",
        caption: "The Moon over the Hill Observatory, at midnight",
        story: "After nine nights of cloud, the sky above the Hill Observatory cleared on Monday, and the whole staff ran up the stairs at once. The Moon was found to be in good order. Saturn has kept its rings, and a small comet, not expected until spring, was discovered loitering near the Twins. The chief astronomer spoke warmly of the new lens, which took two years to grind and one afternoon to carry up the hill, with everybody holding their breath. Members of the public may look through it on Saturday, weather permitting. They are asked to bring a coat, to touch nothing made of brass, and to refrain from wishing upon anything still under study.",
        words: &["TELESCOPE", "COMET", "ECLIPSE", "PLANET", "SATURN", "ORBIT", "GALAXY", "CRATER", "METEOR", "NEBULA", "JUPITER", "MIDNIGHT", "STARLIGHT", "LUNAR", "ZODIAC", "MERCURY", "TWILIGHT", "AURORA", "SOLSTICE", "VENUS", "COSMOS", "NEPTUNE", "EQUINOX", "GRAVITY", "PULSAR", "ZENITH"],
    },
    Edition {
        kicker: "Home and garden",
        headline: "Giant Sunflower Peers Over Wall",
        byline: "By the gardening editor",
        caption: "The bloom in question, drawn from a stepladder",
        story: "A sunflower on Orchard Lane has grown so tall that it now looks into the garden next door, and the neighbours say it has very good manners. Its owner planted a single seed in April and gave it rain water, kind words and the bath mat on cold nights. By July it had passed the gutter. The flower measures eleven feet from boot to bonnet, and bees have been seen queuing. Judges from the county show arrived on Thursday with a tape measure and went home for a longer one. Asked for the secret, the gardener recommended patience, compost, and not going away in August. Seeds will be shared with any reader who brings an envelope.",
        words: &["SUNFLOWER", "ORCHARD", "BLOSSOM", "TROWEL", "COMPOST", "HONEYBEE", "TRELLIS", "LAVENDER", "PETAL", "MARIGOLD", "ROSEMARY", "SEEDLING", "HEDGE", "TULIP", "VIOLET", "BUTTERFLY", "GREENHOUSE", "THYME", "WHEELBARROW", "DAISY", "FOXGLOVE", "POLLEN", "MEADOW", "PEONY", "RAKE", "SPADE"],
    },
    Edition {
        kicker: "Adventures in the air",
        headline: "Balloonist Lands in Wedding, Stays for Cake",
        byline: "By our correspondent aloft",
        caption: "The balloon above the valley, shortly before lunch",
        story: "A balloon that left the fairground at ten on Saturday came down at noon upon the lawn of a country wedding, missing the cake by a yard and the vicar by rather less. The pilot apologised, removed his goggles and was given a chair. He had meant to cross the valley, he said, but the wind had other engagements. The bride pronounced it the best present of the day. Several guests were taken up on a rope to admire the view, among them an aunt who had to be asked twice to come down. The balloon was packed up at dusk and sent home by cart. The pilot will try for the valley again next week and has asked for a list of weddings.",
        words: &["BALLOON", "BASKET", "PILOT", "ALTITUDE", "BALLAST", "CLOUDS", "AVIATOR", "GOGGLES", "DESCENT", "VALLEY", "AIRSHIP", "PROPELLER", "SILK", "GONDOLA", "PARACHUTE", "WINDSOCK", "BIPLANE", "ZEPPELIN", "HANGAR", "FLIGHT", "THERMAL", "GLIDER", "COCKPIT", "TAILWIND", "LANDING", "SKYWARD"],
    },
    Edition {
        kicker: "The expedition",
        headline: "Summit Reached; Sandwiches Forgotten",
        byline: "By runner from the high camp",
        caption: "The north face at first light, from the lower camp",
        story: "Word has come down from the high camp that the north face was climbed on Wednesday, in fine weather and on empty stomachs. The party of five set out by lantern at three in the morning and stood upon the top at eleven, where it was found that the lunch had been left on a rock at the bottom. They shook hands, sang one verse and turned round. The guide reports firm snow, a clear view of four countries and one goat, who seemed surprised. A small flag was left upon the summit, together with a glove, though not on purpose. The climbers will rest a week in the village, whose baker has been warned to expect them.",
        words: &["SUMMIT", "GLACIER", "AVALANCHE", "SHERPA", "BLIZZARD", "LANTERN", "RUCKSACK", "CREVASSE", "EXPLORER", "SNOWSHOE", "ICICLE", "RIDGE", "ALPINE", "CAMPFIRE", "MOUNTAIN", "BOULDER", "PINNACLE", "CLIMBER", "FROST", "GUIDE", "MITTENS", "PLATEAU", "SLEDGE", "CANYON", "TENT", "ECHO"],
    },
    Edition {
        kicker: "The city",
        headline: "New Bridge Opens; Everybody Crosses Twice",
        byline: "By our city reporter",
        caption: "The skyline from the river, on the opening night",
        story: "The new river bridge was opened on Tuesday evening by the mayor, a brass band and a small dog who got there first. By midnight some forty thousand persons had crossed it, and most of them had crossed it back again, there being nothing in particular to do upon the other side. The lamps were lit at eight to loud applause. The engineer, who has spent six years being asked when it would be ready, was carried over upon the shoulders of his riveters. Ferrymen are taking the news calmly and point out that a bridge cannot tell a joke. Office workers in the tall buildings kept their windows burning late so that the river might have something to reflect.",
        words: &["SKYLINE", "BRIDGE", "AVENUE", "TAXICAB", "THEATRE", "LAMPPOST", "SUBWAY", "TOWER", "NEWSSTAND", "ELEVATOR", "TROLLEY", "MARKET", "FOUNTAIN", "JAZZ", "PAVEMENT", "BAKERY", "CROWD", "MUSEUM", "PIGEON", "ROOFTOP", "BOULEVARD", "TELEGRAM", "STEEPLE", "FERRY", "MAYOR", "NEON"],
    },
    Edition {
        kicker: "At the tea table",
        headline: "Perfect Cup of Tea Achieved at Last",
        byline: "By the kitchen correspondent",
        caption: "The cup, moments before it was enjoyed",
        story: "The perfect cup of tea was made on Sunday at a quarter past four, in a kitchen on Chapel Street, and there were two witnesses. The pot had been warmed, the leaves were counted by eye and nobody spoke while it stood. It was poured at four minutes exactly. Those present describe a colour like a good violin. Attempts to repeat the result on Monday were spoiled by conversation. The matter of whether the milk went in first has been referred to a committee, which has already broken into two committees. A plain biscuit was served beside it and is thought to have helped. The cup itself has been washed, dried and put on a high shelf out of respect.",
        words: &["TEAPOT", "SAUCER", "BISCUIT", "KETTLE", "MARMALADE", "SUGAR", "CRUMPET", "HONEY", "TEASPOON", "NAPKIN", "CINNAMON", "SCONE", "LEMON", "PORCELAIN", "BUTTER", "GINGER", "CUSTARD", "PANTRY", "VANILLA", "WAFFLE", "CREAM", "TOAST", "RASPBERRY", "DOILY", "PASTRY", "NUTMEG"],
    },
];
