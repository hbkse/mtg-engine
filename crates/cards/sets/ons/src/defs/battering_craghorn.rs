use crate::ids::BATTERING_CRAGHORN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Battering Craghorn: First strike
// Morph {1}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTERING_CRAGHORN,
        "Battering Craghorn",
        "{2}{R}{R}",
        &["Goat", "Beast"],
        3,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::morph("{1}{R}{R}"))
}
