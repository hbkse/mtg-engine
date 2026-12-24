use crate::ids::CRAGPLATE_BALOTH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cragplate Baloth: Kicker {2}{G}
// This spell can't be countered.
// Hexproof, haste
// If this creature was kicked, it enters with four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAGPLATE_BALOTH,
        "Cragplate Baloth",
        "{5}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Hexproof, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: Some(Condition::Kicked),
    }))
}
