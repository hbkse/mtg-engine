use crate::ids::PINCER_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pincer Spider: Kicker {3}
// Reach
// If this creature was kicked, it enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PINCER_SPIDER, "Pincer Spider", "{2}{G}", &["Spider"], 2, 3)
        .with_ability(Ability::kicker("{3}"))
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: 1.into(),
            condition: Some(Condition::Kicked),
        }))
}
