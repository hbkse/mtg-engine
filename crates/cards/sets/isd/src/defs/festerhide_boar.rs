use crate::ids::FESTERHIDE_BOAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Festerhide Boar: Trample
// Morbid — This creature enters with two +1/+1 counters on it if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FESTERHIDE_BOAR,
        "Festerhide Boar",
        "{3}{G}",
        &["Boar"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::creature_died_this_turn()),
    }))
}
