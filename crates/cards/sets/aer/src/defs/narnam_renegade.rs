use crate::helpers::*;
use crate::ids::NARNAM_RENEGADE;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Narnam Renegade: Deathtouch
// Revolt — This creature enters with a +1/+1 counter on it if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARNAM_RENEGADE,
        "Narnam Renegade",
        "{G}",
        &["Elf", "Warrior"],
        1,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(revolt()),
    }))
}
