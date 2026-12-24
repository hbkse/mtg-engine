use crate::helpers::*;
use crate::ids::THRONE_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};

// Throne Warden: At the beginning of your end step, if you're the monarch, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRONE_WARDEN,
        "Throne Warden",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_are_the_monarch(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("At the beginning of your end step, if you're the monarch, put a +1/+1 counter on this creature."),
    )
}
