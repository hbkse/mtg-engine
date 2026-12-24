use crate::helpers::*;
use crate::ids::ANCESTORS_CHOSEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ancestor's Chosen: First strike (This creature deals combat damage before creatures without first strike.)
// When this creature enters, you gain 1 life for each card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCESTORS_CHOSEN,
        "Ancestor's Chosen",
        "{5}{W}{W}",
        &["Human", "Cleric"],
        4,
        4,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(ObjectFilter::card_in_graveyard().you_own()),
        })
        .with_text("When this creature enters, you gain 1 life for each card in your graveyard."),
    )
}
