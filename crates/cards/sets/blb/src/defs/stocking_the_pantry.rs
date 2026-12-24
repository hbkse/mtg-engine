use crate::helpers::*;
use crate::ids::STOCKING_THE_PANTRY;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Stocking the Pantry: Whenever you put one or more +1/+1 counters on a creature you control, put a supply counter on this enchantment.
// {2}, Remove a supply counter from this enchantment: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STOCKING_THE_PANTRY, "Stocking the Pantry", "{G}")
        .with_ability(
            Ability::triggered(
                // "One or more counters on a creature": once for each
                // creature given counters (603.2c), not once for all.
                Trigger::counters_put(
                    creatures_you_control(),
                    CounterKind::PlusOnePlusOne,
                    Who::You,
                ),
                vec![],
                put_counters(Objects::This, named("supply"), 1),
            )
            .with_text("Whenever you put one or more +1/+1 counters on a creature you control, put a supply counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::RemoveCounters {
                        counter: named("supply"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Remove a supply counter from this enchantment: Draw a card."),
        )
}
