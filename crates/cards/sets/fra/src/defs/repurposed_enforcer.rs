use crate::helpers::*;
use crate::ids::REPURPOSED_ENFORCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Repurposed Enforcer: Whenever this creature attacks, empower Jace X, where X is the number of creatures you control. (...)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPURPOSED_ENFORCER,
        "Repurposed Enforcer",
        "{1}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::empower_jace_by(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::Count,
        }))
        .with_text("Whenever this creature attacks, empower Jace X, where X is the number of creatures you control."),
    )
}
