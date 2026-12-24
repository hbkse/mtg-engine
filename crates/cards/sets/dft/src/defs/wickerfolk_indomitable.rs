use crate::helpers::*;
use crate::ids::WICKERFOLK_INDOMITABLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};

// Wickerfolk Indomitable: You may cast this card from your graveyard by paying 2 life and sacrificing an artifact or creature in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WICKERFOLK_INDOMITABLE,
        "Wickerfolk Indomitable",
        "{3}{B}",
        &["Scarecrow"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::PayLife(2),
        Cost::SacrificeMatching(artifact_or_creature().you_control()),
    ]))
}
