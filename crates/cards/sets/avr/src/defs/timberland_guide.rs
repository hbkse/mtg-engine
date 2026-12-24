use crate::helpers::*;
use crate::ids::TIMBERLAND_GUIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Timberland Guide: When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMBERLAND_GUIDE,
        "Timberland Guide",
        "{1}{G}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
}
