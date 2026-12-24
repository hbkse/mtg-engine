use crate::ids::SKYCLAVE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Skyclave Sentinel: Kicker {4}
// Flying, defender
// If this creature was kicked, it enters with two +1/+1 counters on it.
// As long as this creature has a +1/+1 counter on it, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCLAVE_SENTINEL,
        "Skyclave Sentinel",
        "{3}",
        &["Gargoyle"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::kicker("{4}"))
    .with_keywords(&[Flying, Defender])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 1,
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
