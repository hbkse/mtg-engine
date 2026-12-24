use crate::helpers::*;
use crate::ids::REPUTABLE_MERCHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Reputable Merchant: When this creature enters or dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPUTABLE_MERCHANT,
        "Reputable Merchant",
        "{2/W}{2/B}{2/G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![TargetSpec::creature().you_control()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("When this creature enters or dies, put a +1/+1 counter on target creature you control."),
    )
}
