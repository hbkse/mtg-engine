use crate::helpers::*;
use crate::ids::DUSK_FEASTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Dusk Feaster: Delirium — This spell costs {2} less to cast if there are four or more card types among cards in your graveyard.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSK_FEASTER,
        "Dusk Feaster",
        "{5}{B}{B}",
        &["Vampire"],
        4,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(delirium()),
    })
    .with_keywords(&[Keyword::Flying])
}
