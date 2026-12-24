use crate::ids::DIRGUR_NEMESIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dirgur Nemesis: Defender
// Megamorph {6}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRGUR_NEMESIS,
        "Dirgur Nemesis",
        "{5}{U}",
        &["Serpent"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::megamorph("{6}{U}"))
}
