use crate::helpers::*;
use crate::ids::SELFLESS_CATHAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Selfless Cathar: {1}{W}, Sacrifice this creature: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_CATHAR,
        "Selfless Cathar",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::SacrificeThis],
            vec![],
            pump_team(1, 1),
        )
        .with_text(
            "{1}{W}, Sacrifice this creature: Creatures you control get +1/+1 until end of turn.",
        ),
    )
}
