use crate::helpers::*;
use crate::ids::TOLARIAN_TERROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tolarian Terror: This spell costs {1} less to cast for each instant and sorcery card in your graveyard. Ward {2}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_TERROR,
        "Tolarian Terror",
        "{6}{U}",
        &["Serpent"],
        5,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(instant_or_sorcery_in_graveyard()),
        condition: None,
    })
    .with_ability(Ability::ward("{2}", 0))
}
