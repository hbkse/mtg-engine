use crate::helpers::*;
use crate::ids::BARBARIAN_OUTCAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Barbarian Outcast: When you control no Swamps, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_OUTCAST,
        "Barbarian Outcast",
        "{1}{R}",
        &["Human", "Barbarian", "Beast"],
        2,
        2,
    )
    // Rule 603.8: a state trigger.
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no Swamps, sacrifice this creature."),
    )
}
