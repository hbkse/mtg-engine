use crate::ids::WAR_NAME_ASPIRANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// War-Name Aspirant: Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
// This creature can't be blocked by creatures with power 1 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_NAME_ASPIRANT,
        "War-Name Aspirant",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::you_attacked_this_turn()),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(1)),
    }))
}
