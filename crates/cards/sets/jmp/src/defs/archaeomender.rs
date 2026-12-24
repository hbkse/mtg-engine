use crate::helpers::*;
use crate::ids::ARCHAEOMENDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Archaeomender: When this creature enters, return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHAEOMENDER,
        "Archaeomender",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(return_on_enter(
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Artifact)
            .you_own(),
        "When this creature enters, return target artifact card from your graveyard to your hand.",
    ))
}
