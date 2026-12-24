use crate::helpers::*;
use crate::ids::SYNDICATE_LIQUIDATORS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Syndicate Liquidators: Trample
// Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_LIQUIDATORS,
        "Syndicate Liquidators",
        "{4}{G}",
        &["Orion", "Pirate"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control."),
    )
}
