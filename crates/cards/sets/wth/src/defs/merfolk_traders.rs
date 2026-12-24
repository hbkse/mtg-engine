use crate::helpers::*;
use crate::ids::MERFOLK_TRADERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Merfolk Traders: When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_TRADERS,
        "Merfolk Traders",
        "{1}{U}",
        &["Merfolk"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            discard_for(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
