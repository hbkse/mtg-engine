use crate::helpers::*;
use crate::ids::JUNIPER_ORDER_RANGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Juniper Order Ranger: Whenever another creature you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNIPER_ORDER_RANGER,
        "Juniper Order Ranger",
        "{3}{G}{W}",
        &["Human", "Knight", "Ranger"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Triggering),
                plus_one_counter_on(Objects::This),
            ]),
        )
        .with_text("Whenever another creature you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on this creature."),
    )
}
