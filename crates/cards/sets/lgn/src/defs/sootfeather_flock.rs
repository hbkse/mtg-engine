use crate::ids::SOOTFEATHER_FLOCK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sootfeather Flock: Flying
// Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOOTFEATHER_FLOCK,
        "Sootfeather Flock",
        "{4}{B}",
        &["Bird"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{3}{B}"))
}
