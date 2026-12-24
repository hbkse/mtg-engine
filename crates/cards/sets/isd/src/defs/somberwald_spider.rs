use crate::ids::SOMBERWALD_SPIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Somberwald Spider: Reach (This creature can block creatures with flying.)
// Morbid — This creature enters with two +1/+1 counters on it if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_SPIDER,
        "Somberwald Spider",
        "{4}{G}",
        &["Spider"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::creature_died_this_turn()),
    }))
}
