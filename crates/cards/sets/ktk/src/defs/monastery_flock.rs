use crate::ids::MONASTERY_FLOCK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Monastery Flock: Defender, flying
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONASTERY_FLOCK,
        "Monastery Flock",
        "{2}{U}",
        &["Bird"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(Ability::morph("{U}"))
}
