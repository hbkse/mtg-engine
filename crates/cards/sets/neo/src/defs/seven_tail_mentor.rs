use crate::helpers::*;
use crate::ids::SEVEN_TAIL_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Seven-Tail Mentor: When this creature enters or dies, put a +1/+1 counter on target creature or Vehicle you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVEN_TAIL_MENTOR,
        "Seven-Tail Mentor",
        "{3}{W}",
        &["Fox", "Samurai"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![TargetSpec::object(creature_or_vehicle().you_control())],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters or dies, put a +1/+1 counter on target creature or Vehicle you control."),
    )
}
