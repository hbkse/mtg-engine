use crate::ids::SAGE_EYE_HARRIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sage-Eye Harrier: Flying
// Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_EYE_HARRIER,
        "Sage-Eye Harrier",
        "{4}{W}",
        &["Bird", "Warrior"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{3}{W}"))
}
