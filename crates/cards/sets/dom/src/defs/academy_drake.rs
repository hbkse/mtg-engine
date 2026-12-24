use crate::ids::ACADEMY_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Academy Drake: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Flying
// If this creature was kicked, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACADEMY_DRAKE, "Academy Drake", "{2}{U}", &["Drake"], 2, 2)
        .with_ability(Ability::kicker("{4}"))
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: Some(Condition::Kicked),
        }))
}
