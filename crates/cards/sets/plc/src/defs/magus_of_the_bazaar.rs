use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_BAZAAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Magus of the Bazaar: {T}: Draw two cards, then discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_BAZAAR,
        "Magus of the Bazaar",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(3)]),
        )
        .with_text("{T}: Draw two cards, then discard three cards."),
    )
}
