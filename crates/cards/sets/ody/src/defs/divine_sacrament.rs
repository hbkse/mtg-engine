use crate::helpers::*;
use crate::ids::DIVINE_SACRAMENT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Divine Sacrament: White creatures get +1/+1.
// Threshold — White creatures get an additional +1/+1 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    let white = || ObjectFilter::creature().color(Color::White);
    CardDefinition::enchantment(DIVINE_SACRAMENT, "Divine Sacrament", "{1}{W}{W}")
        .with_ability(Ability::anthem(white(), 1, 1))
        .with_ability(Ability::as_long_as(
            threshold(),
            StaticAbility::ModifyPowerToughness {
                filter: white(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
}
