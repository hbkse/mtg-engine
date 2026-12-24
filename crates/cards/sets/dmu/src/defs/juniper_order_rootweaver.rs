use crate::helpers::*;
use crate::ids::JUNIPER_ORDER_ROOTWEAVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::TargetSpec;

// Juniper Order Rootweaver: Kicker {G} (You may pay an additional {G} as you cast this spell.)
// When this creature enters, if it was kicked, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNIPER_ORDER_ROOTWEAVER,
        "Juniper Order Rootweaver",
        "{1}{W}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, put a +1/+1 counter on target creature you control."),
    )
}
