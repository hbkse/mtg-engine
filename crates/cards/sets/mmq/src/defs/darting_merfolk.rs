use crate::helpers::*;
use crate::ids::DARTING_MERFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Darting Merfolk: {U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARTING_MERFOLK,
        "Darting Merfolk",
        "{1}{U}",
        &["Merfolk"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{U}: Return this creature to its owner's hand."),
    )
}
