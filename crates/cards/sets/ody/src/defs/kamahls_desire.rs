use crate::helpers::*;
use crate::ids::KAMAHLS_DESIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Kamahl's Desire: Enchant creature
// Enchanted creature has first strike.
// Threshold — Enchanted creature gets +3/+0 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KAMAHLS_DESIRE,
        "Kamahl's Desire",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(attached_has(Ability::Keyword(Keyword::FirstStrike)))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
