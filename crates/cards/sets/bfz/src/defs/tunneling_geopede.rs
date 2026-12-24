use crate::helpers::*;
use crate::ids::TUNNELING_GEOPEDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tunneling Geopede: Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUNNELING_GEOPEDE,
        "Tunneling Geopede",
        "{2}{R}",
        &["Insect"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], damage_each_opponent(1))
            .with_text("Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent."),
    )
}
