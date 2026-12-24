use crate::ids::UNTAMED_KAVU;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Untamed Kavu: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// Vigilance, trample
// If this creature was kicked, it enters with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNTAMED_KAVU, "Untamed Kavu", "{1}{G}", &["Kavu"], 2, 2)
        .with_ability(Ability::kicker("{3}"))
        .with_keywords(&[Vigilance, Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: Some(Condition::Kicked),
        }))
}
