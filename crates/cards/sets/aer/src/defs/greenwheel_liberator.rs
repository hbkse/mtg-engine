use crate::helpers::*;
use crate::ids::GREENWHEEL_LIBERATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Greenwheel Liberator: Revolt — This creature enters with two +1/+1 counters on it if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENWHEEL_LIBERATOR,
        "Greenwheel Liberator",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(revolt()),
    }))
}
