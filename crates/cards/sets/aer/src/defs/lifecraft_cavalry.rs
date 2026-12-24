use crate::helpers::*;
use crate::ids::LIFECRAFT_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Lifecraft Cavalry: Trample
// Revolt — This creature enters with two +1/+1 counters on it if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIFECRAFT_CAVALRY,
        "Lifecraft Cavalry",
        "{4}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(revolt()),
    }))
}
