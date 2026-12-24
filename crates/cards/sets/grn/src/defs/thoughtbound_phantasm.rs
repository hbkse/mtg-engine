use crate::helpers::*;
use crate::ids::THOUGHTBOUND_PHANTASM;
use mtg_engine_core::ability::{Ability, Keyword::Defender, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thoughtbound Phantasm: Defender
// Whenever you surveil, put a +1/+1 counter on this creature.
// As long as this creature has three or more +1/+1 counters on it, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTBOUND_PHANTASM,
        "Thoughtbound Phantasm",
        "{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::surveils(Who::You),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you surveil, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 3,
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
