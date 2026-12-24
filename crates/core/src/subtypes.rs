//! Subtypes (rule 205.3): each card type has its own list of subtypes, and
//! an object's subtypes belong to its card types.
//!
//! Rules embodied here:
//! - 205.3b: subtypes of each card type are listed after the dash; the lists
//!   below are the ones the rules give (205.3g-205.3m).
//! - 205.3d: an object can't gain a subtype that doesn't correspond to one
//!   of its types, and 205.1a: loses a card type's subtypes with the type
//!   (`corresponds_to`); setting subtypes replaces those of the same kind
//!   (`same_kind`, `set_subtypes`).
//! - 205.3e: a player told to choose a subtype must choose one existing
//!   subtype of the right card type (`creature_type_named`).
//! - 205.3i / 305.6: the basic land types and their mana (`basic_land_mana`).
//!
//! The rules print some subtypes with a curly apostrophe (Urza’s,
//! Jem’Hadar, Na’kuhl, Vau-N’Akat); the card data's type lines use a
//! straight one, so the lists below do too, to match the cards' subtypes.

use crate::card::CardType;
use crate::mana::ManaType;

/// Rule 205.3g: the artifact types.
pub const ARTIFACT_TYPES: &[&str] = &[
    "Attraction",
    "Blood",
    "Bobblehead",
    "Book",
    "Clue",
    "Communicator",
    "Contraption",
    "Equipment",
    "Food",
    "Fortification",
    "Gold",
    "Heartwood",
    "Incubator",
    "Infinity",
    "Junk",
    "Lander",
    "Map",
    "Mutagen",
    "Powerstone",
    "Spacecraft",
    "Stone",
    "Treasure",
    "Vehicle",
    "Vibranium",
];

/// Rule 205.3h: the enchantment types.
pub const ENCHANTMENT_TYPES: &[&str] = &[
    "Aura",
    "Background",
    "Cartouche",
    "Case",
    "Class",
    "Curse",
    "Plan",
    "Role",
    "Room",
    "Rune",
    "Saga",
    "Shard",
    "Shrine",
];

/// Rule 205.3i: the land types.
pub const LAND_TYPES: &[&str] = &[
    "Cave",
    "Desert",
    "Forest",
    "Gate",
    "Island",
    "Lair",
    "Locus",
    "Mine",
    "Mountain",
    "Plains",
    "Planet",
    "Power-Plant",
    "Sphere",
    "Swamp",
    "Tower",
    "Town",
    "Urza's",
];

/// Rule 205.3j: the planeswalker types.
pub const PLANESWALKER_TYPES: &[&str] = &[
    "Ajani",
    "Aminatou",
    "Angrath",
    "Arlinn",
    "Arzakon",
    "Ashiok",
    "Bahamut",
    "Basri",
    "Bolas",
    "Calix",
    "Chandra",
    "Comet",
    "Dack",
    "Dakkon",
    "Daretti",
    "Davriel",
    "Dellian",
    "Dihada",
    "Domri",
    "Dovin",
    "Dyfed",
    "Ellywick",
    "Elminster",
    "Elspeth",
    "Estrid",
    "Feroz",
    "Freyalise",
    "Garruk",
    "Gideon",
    "Greensleeves",
    "Grist",
    "Guff",
    "Huatli",
    "Jace",
    "Jared",
    "Jaya",
    "Jeska",
    "Kaito",
    "Karn",
    "Kasmina",
    "Kaya",
    "Kiora",
    "Koth",
    "Liliana",
    "Lolth",
    "Lukka",
    "Minsc",
    "Mordenkainen",
    "Nahiri",
    "Narset",
    "Niko",
    "Nissa",
    "Nixilis",
    "Oko",
    "Quintorius",
    "Ral",
    "Rowan",
    "Saheeli",
    "Samut",
    "Sarkhan",
    "Serra",
    "Sifa",
    "Sivitri",
    "Sorin",
    "Szat",
    "Tamiyo",
    "Tasha",
    "Teferi",
    "Teyo",
    "Tezzeret",
    "Thomil",
    "Tibalt",
    "Tyvar",
    "Ugin",
    "Urza",
    "Venser",
    "Vivien",
    "Vraska",
    "Vronos",
    "Will",
    "Windgrace",
    "Worzel",
    "Wrenn",
    "Xenagos",
    "Yanggu",
    "Yanling",
    "Zariel",
];

/// Rule 205.3k: the spell types, shared by instants and sorceries.
pub const SPELL_TYPES: &[&str] = &["Adventure", "Arcane", "Lesson", "Omen", "Trap"];

/// Rule 205.3m: the creature types, shared by creatures and kindreds.
pub const CREATURE_TYPES: &[&str] = &[
    "Time Lord",
    "Advisor",
    "Aenar",
    "Aetherborn",
    "Alien",
    "Ally",
    "Andorian",
    "Android",
    "Angel",
    "Antelope",
    "Ape",
    "Archer",
    "Archon",
    "Armadillo",
    "Army",
    "Artificer",
    "Assassin",
    "Assembly-Worker",
    "Astartes",
    "Atog",
    "Aurochs",
    "Avatar",
    "Azra",
    "Badger",
    "Bajoran",
    "Balloon",
    "Barbarian",
    "Bard",
    "Basilisk",
    "Bat",
    "Bear",
    "Beast",
    "Beaver",
    "Beeble",
    "Beholder",
    "Berserker",
    "Betazoid",
    "Bird",
    "Bison",
    "Blinkmoth",
    "Boar",
    "Bolian",
    "Borg",
    "Brikar",
    "Bringer",
    "Brushwagg",
    "Caitian",
    "Camarid",
    "Camel",
    "Capybara",
    "Cardassian",
    "Caribou",
    "Carrier",
    "Cat",
    "Centaur",
    "Child",
    "Chimera",
    "Citizen",
    "Cleric",
    "Clown",
    "Cockatrice",
    "Construct",
    "Coward",
    "Coyote",
    "Crab",
    "Crocodile",
    "C'tan",
    "Custodes",
    "Cyberman",
    "Cyclops",
    "Dalek",
    "Dauthi",
    "Demigod",
    "Demon",
    "Denobulan",
    "Deserter",
    "Detective",
    "Devil",
    "Dinosaur",
    "Djinn",
    "Doctor",
    "Dog",
    "Dragon",
    "Drake",
    "Dreadnought",
    "Drix",
    "Drone",
    "Druid",
    "Dryad",
    "Dwarf",
    "Echidna",
    "Edosian",
    "Efreet",
    "Egg",
    "El-Aurian",
    "Elder",
    "Eldrazi",
    "Elemental",
    "Elephant",
    "Elf",
    "Elk",
    "Employee",
    "Eternal",
    "Excalbian",
    "Eye",
    "Faerie",
    "Ferengi",
    "Ferret",
    "Fish",
    "Flagbearer",
    "Fox",
    "Fractal",
    "Frog",
    "Fungus",
    "Gamer",
    "Gamma",
    "Gargoyle",
    "Germ",
    "Giant",
    "Giraffe",
    "Gith",
    "Glimmer",
    "Gnoll",
    "Gnome",
    "Goat",
    "Goblin",
    "God",
    "Golem",
    "Gorgon",
    "Gorn",
    "Graveborn",
    "Gremlin",
    "Griffin",
    "Guest",
    "Hag",
    "Halfling",
    "Hamster",
    "Harpy",
    "Hedgehog",
    "Hellion",
    "Hero",
    "Hippo",
    "Hippogriff",
    "Hirogen",
    "Homarid",
    "Homunculus",
    "Horror",
    "Horse",
    "Human",
    "Hydra",
    "Hyena",
    "Illusion",
    "Illyrian",
    "Imp",
    "Incarnation",
    "Inhuman",
    "Inkling",
    "Inquisitor",
    "Insect",
    "Jackal",
    "Jellyfish",
    "Jem'Hadar",
    "Juggernaut",
    "Kangaroo",
    "Kavu",
    "Kelpien",
    "Kirin",
    "Kithkin",
    "Klingon",
    "Knight",
    "Kobold",
    "Kor",
    "Kraken",
    "Kree",
    "Kwejian",
    "Llama",
    "Lamia",
    "Lammasu",
    "Lanthanite",
    "Leech",
    "Lemur",
    "Leviathan",
    "Lhurgoyf",
    "Licid",
    "Lizard",
    "Lobster",
    "Manticore",
    "Masticore",
    "Medusan",
    "Melkotian",
    "Mercenary",
    "Merfolk",
    "Metathran",
    "Minion",
    "Minotaur",
    "Mite",
    "Mole",
    "Monger",
    "Mongoose",
    "Monk",
    "Monkey",
    "Moogle",
    "Moonfolk",
    "Mount",
    "Mouse",
    "Mutant",
    "Myr",
    "Mystic",
    "Na'kuhl",
    "Nautilus",
    "Necron",
    "Nephilim",
    "Nightmare",
    "Nightstalker",
    "Ninja",
    "Noble",
    "Noggle",
    "Nomad",
    "Nymph",
    "Ocampa",
    "Octopus",
    "Officer",
    "Ogre",
    "Ooze",
    "Orb",
    "Orc",
    "Orgg",
    "Orion",
    "Otter",
    "Ouphe",
    "Ox",
    "Oyster",
    "Pangolin",
    "Peasant",
    "Pegasus",
    "Pentavite",
    "Performer",
    "Pest",
    "Phelddagrif",
    "Phoenix",
    "Phyrexian",
    "Pilot",
    "Pincher",
    "Pirate",
    "Plant",
    "Platypus",
    "Porcupine",
    "Possum",
    "Praetor",
    "Primarch",
    "Prism",
    "Processor",
    "Q",
    "Qu",
    "Rabbit",
    "Raccoon",
    "Ranger",
    "Rat",
    "Rebel",
    "Reflection",
    "Rhino",
    "Rigger",
    "Robot",
    "Rogue",
    "Romulan",
    "Sable",
    "Salamander",
    "Samurai",
    "Sand",
    "Saproling",
    "Satyr",
    "Scarecrow",
    "Scientist",
    "Scion",
    "Scorpion",
    "Scout",
    "Sculpture",
    "Seal",
    "Serf",
    "Serpent",
    "Servo",
    "Shade",
    "Shaman",
    "Shapeshifter",
    "Shark",
    "Sheep",
    "Shi'ar",
    "Siren",
    "Skeleton",
    "Skrull",
    "Skunk",
    "Slith",
    "Sliver",
    "Sloth",
    "Slug",
    "Snail",
    "Snake",
    "Soldier",
    "Soltari",
    "Sorcerer",
    "Spawn",
    "Specter",
    "Spellshaper",
    "Sphinx",
    "Spider",
    "Spike",
    "Spirit",
    "Splinter",
    "Sponge",
    "Spy",
    "Squid",
    "Squirrel",
    "Starfish",
    "Surrakar",
    "Survivor",
    "Symbiote",
    "Synth",
    "Talaxian",
    "Talosian",
    "Tamarian",
    "Tellarite",
    "Tentacle",
    "Tetravite",
    "Thalakos",
    "Tholian",
    "Thopter",
    "Thrull",
    "Tiefling",
    "Tosk",
    "Toy",
    "Treefolk",
    "Tribble",
    "Trill",
    "Trilobite",
    "Triskelavite",
    "Troll",
    "Turtle",
    "Tyranid",
    "Unicorn",
    "Utrom",
    "Vampire",
    "Varmint",
    "Vau-N'Akat",
    "Vedalken",
    "Villain",
    "Volver",
    "Vorta",
    "Vulcan",
    "Wall",
    "Walrus",
    "Warlock",
    "Warrior",
    "Weasel",
    "Weird",
    "Werewolf",
    "Whale",
    "Wizard",
    "Wolf",
    "Wolverine",
    "Wombat",
    "Worm",
    "Wraith",
    "Wurm",
    "Xindi",
    "Yeti",
    "Zombie",
    "Zubera",
];

/// Rule 205.3i: the basic land types, with the mana each one's intrinsic
/// ability adds (rule 305.6).
pub const BASIC_LAND_TYPES: [(&str, ManaType); 5] = [
    ("Plains", ManaType::White),
    ("Island", ManaType::Blue),
    ("Swamp", ManaType::Black),
    ("Mountain", ManaType::Red),
    ("Forest", ManaType::Green),
];

/// Rules 205.3i / 305.6: the land types that aren't basic.
pub fn nonbasic_land_types() -> impl Iterator<Item = &'static str> {
    LAND_TYPES
        .iter()
        .copied()
        .filter(|t| basic_land_mana(t).is_none())
}

/// Rule 305.6: the mana a basic land type's intrinsic ability adds.
pub fn basic_land_mana(subtype: &str) -> Option<ManaType> {
    BASIC_LAND_TYPES
        .iter()
        .find(|(t, _)| *t == subtype)
        .map(|(_, m)| *m)
}

pub fn is_land_type(subtype: &str) -> bool {
    LAND_TYPES.contains(&subtype)
}

/// One of the creature types (rule 205.3m).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CreatureType(&'static str);

impl CreatureType {
    /// The creature type a card names.
    pub fn named(name: &str) -> CreatureType {
        CreatureType(creature_type_named(name).expect("a creature type (rule 205.3m)"))
    }

    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl serde::Serialize for CreatureType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.0)
    }
}

impl<'de> serde::Deserialize<'de> for CreatureType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<CreatureType, D::Error> {
        let name = String::deserialize(d)?;
        creature_type_named(&name)
            .map(CreatureType)
            .ok_or_else(|| serde::de::Error::custom("not a creature type"))
    }
}

impl schemars::JsonSchema for CreatureType {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "CreatureType".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        String::json_schema(generator)
    }
}

/// Rule 205.3e: the creature type a player means by `name` (ignoring case
/// and surrounding spaces), if it is one; anything else can't be chosen.
pub fn creature_type_named(name: &str) -> Option<&'static str> {
    let name = name.trim();
    CREATURE_TYPES
        .iter()
        .copied()
        .find(|t| t.eq_ignore_ascii_case(name))
}

/// The subtype lists of rules 205.3g-m, one per kind of subtype.
fn lists() -> [(&'static [&'static str], &'static [CardType]); 6] {
    [
        (ARTIFACT_TYPES, &[CardType::Artifact]),
        // Rule 308.2: kindred subtypes are creature types.
        (CREATURE_TYPES, &[CardType::Creature, CardType::Kindred]),
        (ENCHANTMENT_TYPES, &[CardType::Enchantment]),
        (LAND_TYPES, &[CardType::Land]),
        (PLANESWALKER_TYPES, &[CardType::Planeswalker]),
        (SPELL_TYPES, &[CardType::Instant, CardType::Sorcery]),
    ]
}

/// Which list `subtype` is on (an index into `lists`), if any: the first
/// one, looked up in an index of every list built once (the layers ask for
/// every subtype of every object they compute).
fn kind_of(subtype: &str) -> Option<usize> {
    static INDEX: std::sync::OnceLock<std::collections::HashMap<&'static str, usize>> =
        std::sync::OnceLock::new();
    INDEX
        .get_or_init(|| {
            let mut index = std::collections::HashMap::new();
            for (kind, (list, _)) in lists().iter().enumerate() {
                for t in *list {
                    index.entry(*t).or_insert(kind);
                }
            }
            index
        })
        .get(subtype)
        .copied()
}

/// Rule 205.1a: whether two subtypes are of the same kind (both creature
/// types, both land types, ...), so setting one replaces the other.
pub fn same_kind(a: &str, b: &str) -> bool {
    match (kind_of(a), kind_of(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// Rule 205.3i: the land type of this name, however it's capitalised.
pub fn land_type_named(name: &str) -> Option<&'static str> {
    LAND_TYPES
        .iter()
        .find(|t| t.eq_ignore_ascii_case(name.trim()))
        .copied()
}

/// The planeswalker type (rule 205.3j) with this name, in any case.
pub fn planeswalker_type_named(name: &str) -> Option<&'static str> {
    PLANESWALKER_TYPES
        .iter()
        .find(|t| t.eq_ignore_ascii_case(name.trim()))
        .copied()
}

/// Rule 205.1a: an effect that sets subtypes replaces only the existing
/// subtypes of the same kind ("it's a Demon" replaces creature types, and
/// an Equipment stays); the new ones are added after.
pub fn set_subtypes(subtypes: &mut Vec<String>, new: &[String]) {
    subtypes.retain(|t| !new.iter().any(|n| same_kind(t, n)));
    for t in new {
        if !subtypes.contains(t) {
            subtypes.push(t.clone());
        }
    }
}

/// A basic land type (rule 305.6).
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum BasicLandType {
    Plains,
    Island,
    Swamp,
    Mountain,
    Forest,
}

impl BasicLandType {
    /// The subtype, as a card's type line has it.
    pub fn name(self) -> &'static str {
        match self {
            BasicLandType::Plains => "Plains",
            BasicLandType::Island => "Island",
            BasicLandType::Swamp => "Swamp",
            BasicLandType::Mountain => "Mountain",
            BasicLandType::Forest => "Forest",
        }
    }
}

/// Rules 205.3d / 205.1a: whether `subtype` belongs to one of `types`
/// (creature types go with creatures and kindreds, 205.3m; spell types
/// with instants and sorceries, 205.3k; ...). A subtype the rules don't
/// list is left alone.
pub fn corresponds_to(subtype: &str, types: &[CardType]) -> bool {
    let Some(kind) = kind_of(subtype) else {
        return true;
    };
    lists()[kind].1.iter().any(|t| types.contains(t))
}
