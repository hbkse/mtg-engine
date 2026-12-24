use crate::helpers::*;
use crate::ids::SIFS_SPEARMASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Sif's Spearmaster: {T}: This creature deals damage equal to its power to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIFS_SPEARMASTER,
        "Sif's Spearmaster",
        "{2}{R}",
        &["God", "Warrior", "Hero"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            deals_its(Objects::This, 0, Quantity::Power),
        )
        .with_text("{T}: This creature deals damage equal to its power to target opponent."),
    )
}
