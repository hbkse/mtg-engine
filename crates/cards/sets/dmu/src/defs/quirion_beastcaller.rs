use crate::helpers::*;
use crate::ids::QUIRION_BEASTCALLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quirion Beastcaller: Whenever you cast a creature spell, put a +1/+1 counter on this creature.
// When this creature dies, distribute X +1/+1 counters among any number of target creatures you control, where X is the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUIRION_BEASTCALLER,
        "Quirion Beastcaller",
        "{1}{G}",
        &["Dryad", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a creature spell, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()
                .you_control()
                .divided_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                })],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("When this creature dies, distribute X +1/+1 counters among any number of target creatures you control, where X is the number of +1/+1 counters on this creature."),
    )
}
