use crate::helpers::*;
use crate::ids::NIGHT_MARKET_AERONAUT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Night Market Aeronaut: Flying
// Revolt — This creature enters with a +1/+1 counter on it if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_MARKET_AERONAUT,
        "Night Market Aeronaut",
        "{3}{B}",
        &["Aetherborn", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(revolt()),
    }))
}
