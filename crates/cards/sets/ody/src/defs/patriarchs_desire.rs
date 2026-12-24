use crate::helpers::*;
use crate::ids::PATRIARCHS_DESIRE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Patriarch's Desire: Enchant creature
// Enchanted creature gets +2/-2.
// Threshold — Enchanted creature gets an additional +2/-2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PATRIARCHS_DESIRE,
        "Patriarch's Desire",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -2))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(-2),
        },
    ))
}
