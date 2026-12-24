use crate::helpers::*;
use crate::ids::SUPPORT_MISSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Support Mission: Whenever a creature you control enters, put a quest counter on this enchantment. Put a +1/+1 counter on that creature. If this enchantment has five or more quest counters on it, instead put two +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUPPORT_MISSION, "Support Mission", "{2}{G}").with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::enters(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("quest"), 1),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("quest")),
                        },
                        n: 5,
                    },
                    put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 2),
                    put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 1),
                ),
            ]),
        )
        .with_text("Whenever a creature you control enters, put a quest counter on this enchantment. Put a +1/+1 counter on that creature. If this enchantment has five or more quest counters on it, instead put two +1/+1 counters on that creature."),
    )
}
