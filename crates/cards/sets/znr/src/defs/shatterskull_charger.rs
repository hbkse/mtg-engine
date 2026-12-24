use crate::ids::SHATTERSKULL_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shatterskull Charger: Kicker {2}
// Trample, haste
// If this creature was kicked, it enters with a +1/+1 counter on it.
// At the beginning of your end step, if this creature doesn't have a +1/+1 counter on it, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERSKULL_CHARGER,
        "Shatterskull Charger",
        "{1}{R}{R}",
        &["Giant", "Warrior"],
        4,
        3,
    )
    .with_ability(Ability::kicker("{2}"))
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountEquals {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 0,
            },
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of your end step, if this creature doesn't have a +1/+1 counter on it, return it to its owner's hand."),
    )
}
