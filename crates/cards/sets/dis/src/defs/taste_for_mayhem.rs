use crate::helpers::*;
use crate::ids::TASTE_FOR_MAYHEM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Taste for Mayhem: Enchant creature
// Enchanted creature gets +2/+0.
// Hellbent — Enchanted creature gets an additional +2/+0 as long as you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TASTE_FOR_MAYHEM,
        "Taste for Mayhem",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::as_long_as(
        hellbent(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
