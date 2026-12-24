use crate::ids::SHALAIS_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shalai's Acolyte: Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
// Flying
// If this creature was kicked, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHALAIS_ACOLYTE,
        "Shalai's Acolyte",
        "{4}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_ability(Ability::kicker("{1}{G}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: 2.into(),
        condition: Some(Condition::Kicked),
    }))
}
