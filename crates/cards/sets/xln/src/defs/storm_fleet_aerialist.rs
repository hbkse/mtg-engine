use crate::ids::STORM_FLEET_AERIALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Storm Fleet Aerialist: Flying
// Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_AERIALIST,
        "Storm Fleet Aerialist",
        "{1}{U}",
        &["Human", "Pirate"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::you_attacked_this_turn()),
    }))
}
