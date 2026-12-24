use crate::helpers::*;
use crate::ids::TRIBUTE_TO_THE_WORLD_TREE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tribute to the World Tree: Whenever a creature you control enters, draw a card if its power is 3 or greater. Otherwise, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIBUTE_TO_THE_WORLD_TREE, "Tribute to the World Tree", "{G}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::creature().min_power(3),
                    },
                    Effect::draw(1),
                    put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 2),
                ),
            )
            .with_text("Whenever a creature you control enters, draw a card if its power is 3 or greater. Otherwise, put two +1/+1 counters on it."),
        )
}
