use crate::ids::HAMLETBACK_GOLIATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hamletback Goliath: Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMLETBACK_GOLIATH,
        "Hamletback Goliath",
        "{6}{R}",
        &["Giant", "Warrior"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            // Another creature, whoever controls it.
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                }),
            },
        )
        .with_text("Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power."),
    )
}
