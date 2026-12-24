use crate::ids::STRONGHOLD_CONFESSOR;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Stronghold Confessor: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// Menace (This creature can't be blocked except by two or more creatures.)
// If this creature was kicked, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_CONFESSOR,
        "Stronghold Confessor",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{3}"))
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
}
