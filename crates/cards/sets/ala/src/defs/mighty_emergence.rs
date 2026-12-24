use crate::helpers::*;
use crate::ids::MIGHTY_EMERGENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Mighty Emergence: Whenever a creature you control with power 5 or greater enters, you may put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIGHTY_EMERGENCE, "Mighty Emergence", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(5)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                }),
            },
        )
        .with_text("Whenever a creature you control with power 5 or greater enters, you may put two +1/+1 counters on it."),
    )
}
