use crate::helpers::*;
use crate::ids::BRISTLY_BILL_SPINE_SOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bristly Bill, Spine Sower: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature.
// {3}{G}{G}: Double the number of +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISTLY_BILL_SPINE_SOWER,
        "Bristly Bill, Spine Sower",
        "{1}{G}",
        &["Plant", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(landfall(), vec![TargetSpec::creature()], plus_counter(0))
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{G}")],
            vec![],
            Effect::DoubleCounters {
                on: Objects::Matching(creatures_you_control()),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("{3}{G}{G}: Double the number of +1/+1 counters on each creature you control."),
    )
}
