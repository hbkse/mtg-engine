use crate::helpers::*;
use crate::ids::PICARD_STEADFAST_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Picard, Steadfast Captain: Whenever Picard enters or attacks, put two +1/+1 counters on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PICARD_STEADFAST_CAPTAIN,
        "Picard, Steadfast Captain",
        "{4}{W}{W}",
        &["Human", "Officer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one(Objects::Target(0), 2),
        )
        .with_text("Whenever Picard enters or attacks, put two +1/+1 counters on another target creature you control."),
    )
}
