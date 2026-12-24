use crate::helpers::*;
use crate::ids::CEPHALID_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Cephalid Sage: Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature enters, draw three cards, then discard two cards."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEPHALID_SAGE, "Cephalid Sage", "{3}{U}", &["Octopus"], 2, 3)
        .with_ability(threshold_has(
            Ability::when_enters(player_draws_then_discards(PlayerRef::Controller, 3, 2))
                .with_text("When this creature enters, draw three cards, then discard two cards."),
        ))
}
