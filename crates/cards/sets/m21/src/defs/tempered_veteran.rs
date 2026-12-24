use crate::helpers::*;
use crate::ids::TEMPERED_VETERAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tempered Veteran: {W}, {T}: Put a +1/+1 counter on target creature with a +1/+1 counter on it.
// {4}{W}{W}, {T}: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPERED_VETERAN,
        "Tempered Veteran",
        "{1}{W}",
        &["Human", "Knight"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            plus_counter(0),
        )
        .with_text("{W}, {T}: Put a +1/+1 counter on target creature with a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("{4}{W}{W}, {T}: Put a +1/+1 counter on target creature."),
    )
}
