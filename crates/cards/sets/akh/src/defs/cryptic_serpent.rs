use crate::helpers::*;
use crate::ids::CRYPTIC_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cryptic Serpent: This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTIC_SERPENT,
        "Cryptic Serpent",
        "{5}{U}{U}",
        &["Serpent"],
        6,
        5,
    )
    // Rule 118.7a.
    .with_ability(Ability::CostsLessBy(count(
        instant_or_sorcery_in_your_graveyard(),
    )))
}
