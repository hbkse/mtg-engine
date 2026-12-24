use crate::helpers::*;
use crate::ids::ANCIENT_LUMBERKNOT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Ancient Lumberknot: Each creature you control with toughness greater than its power assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_LUMBERKNOT,
        "Ancient Lumberknot",
        "{2}{B}{G}",
        &["Treefolk"],
        1,
        4,
    )
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control().toughness_above_power(),
        },
    ))
}
