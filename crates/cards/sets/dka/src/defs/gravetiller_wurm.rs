use crate::ids::GRAVETILLER_WURM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gravetiller Wurm: Trample
// Morbid — This creature enters with four +1/+1 counters on it if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVETILLER_WURM,
        "Gravetiller Wurm",
        "{5}{G}",
        &["Wurm"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: Some(Condition::creature_died_this_turn()),
    }))
}
