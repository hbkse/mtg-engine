use crate::helpers::ice_age::draw_next_upkeep;
use crate::ids::CARRIER_PIGEONS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Carrier Pigeons: Flying
// When this creature enters, draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRIER_PIGEONS,
        "Carrier Pigeons",
        "{3}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text(
            "When this creature enters, draw a card at the beginning of the next turn's upkeep.",
        ),
    )
}
