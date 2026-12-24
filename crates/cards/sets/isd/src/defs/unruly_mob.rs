use crate::helpers::*;
use crate::ids::UNRULY_MOB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Unruly Mob: Whenever another creature you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNRULY_MOB, "Unruly Mob", "{1}{W}", &["Human"], 1, 1).with_ability(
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
