use crate::ids::BALOTH_GORGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Baloth Gorger: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// If this creature was kicked, it enters with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALOTH_GORGER,
        "Baloth Gorger",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::kicker("{4}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: Some(Condition::Kicked),
    }))
}
