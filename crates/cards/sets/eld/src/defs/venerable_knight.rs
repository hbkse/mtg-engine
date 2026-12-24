use crate::helpers::*;
use crate::ids::VENERABLE_KNIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venerable Knight: When this creature dies, put a +1/+1 counter on target Knight you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERABLE_KNIGHT,
        "Venerable Knight",
        "{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Knight").you_control(),
            )],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target Knight you control."),
    )
}
