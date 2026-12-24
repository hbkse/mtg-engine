use crate::helpers::*;
use crate::ids::GAVONY_UNHALLOWED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Gavony Unhallowed: Whenever another creature you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAVONY_UNHALLOWED,
        "Gavony Unhallowed",
        "{3}{B}",
        &["Zombie"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever another creature you control dies, put a +1/+1 counter on this creature.",
        ),
    )
}
