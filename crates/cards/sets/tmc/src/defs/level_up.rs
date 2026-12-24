use crate::helpers::*;
use crate::ids::LEVEL_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Level Up: Enchant creature
// When this Aura enters, put a +1/+1 counter on enchanted creature.
// Enchanted creature has "Whenever this creature attacks, double the number of +1/+1 counters on it. Then if it has power 10 or greater, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(LEVEL_UP, "Level Up", "{1}{G}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(plus_one_counter_on(Objects::Attached)).with_text("When this Aura enters, put a +1/+1 counter on enchanted creature."),
        )
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::when_attacks(Effect::seq(vec![
                Effect::DoubleCounters {
                    on: Objects::This,
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                        n: 10,
                    },
                    Effect::draw(1),
                ),
            ]))
            .with_text("Whenever this creature attacks, double the number of +1/+1 counters on it. Then if it has power 10 or greater, draw a card."),
        ))
}
