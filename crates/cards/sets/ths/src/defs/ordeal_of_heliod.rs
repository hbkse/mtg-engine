use crate::helpers::*;
use crate::ids::ORDEAL_OF_HELIOD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ordeal of Heliod: Enchant creature
// Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if it has three or more +1/+1 counters on it, sacrifice this Aura.
// When you sacrifice this Aura, you gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ORDEAL_OF_HELIOD,
        "Ordeal of Heliod",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::triggered(
        Trigger::attacks(ObjectFilter::attached()),
        vec![],
        Effect::seq(vec![
            plus_counter(Objects::Triggering),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                    n: 3,
                },
                Effect::sacrifice(Objects::This),
            ),
        ]),
    ).with_text("Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if it has three or more +1/+1 counters on it, sacrifice this Aura."))
    .with_ability(Ability::triggered(
        Trigger::sacrificed(ObjectFilter::attached_self()),
        vec![],
        Effect::gain_life(10),
    ).with_text("When you sacrifice this Aura, you gain 10 life."))
}
