use crate::ids::PORPHYRY_NODES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Porphyry Nodes: At the beginning of your upkeep, destroy the creature with the least power. It can't be regenerated. If two or more creatures are tied for least power, you choose one of them.
// When there are no creatures on the battlefield, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    let least = ObjectFilter::creature().max_power_amount(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature()),
        what: Aggregate::LeastPower,
    });
    CardDefinition::enchantment(PORPHYRY_NODES, "Porphyry Nodes", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 608.2d: the choice is among those tied only.
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, least, 1).named("chosen"),
                    Effect::destroy_no_regeneration(Objects::named("chosen")),
                ]),
            )
            .with_text("At the beginning of your upkeep, destroy the creature with the least power. It can't be regenerated. If two or more creatures are tied for least power, you choose one of them."),
        )
        // Rule 603.8: a state trigger.
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When there are no creatures on the battlefield, sacrifice this enchantment."),
        )
}
