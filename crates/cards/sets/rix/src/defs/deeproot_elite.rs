use crate::helpers::*;
use crate::ids::DEEPROOT_ELITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deeproot Elite: Whenever another Merfolk you control enters, put a +1/+1 counter on target Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPROOT_ELITE,
        "Deeproot Elite",
        "{1}{G}",
        &["Merfolk", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Merfolk")
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever another Merfolk you control enters, put a +1/+1 counter on target Merfolk you control."),
    )
}
