use crate::helpers::*;
use crate::ids::CHALLENGER_TROLL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Challenger Troll: Each creature you control with power 4 or greater can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHALLENGER_TROLL,
        "Challenger Troll",
        "{4}{G}",
        &["Troll"],
        6,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().min_power(4),
        restriction: Restriction::MaxBlockers(1),
    }))
}
