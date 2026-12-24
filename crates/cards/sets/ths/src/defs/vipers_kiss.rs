use crate::ids::VIPERS_KISS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Viper's Kiss: Enchant creature
// Enchanted creature gets -1/-1, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(VIPERS_KISS, "Viper's Kiss", "{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
        // Rules 602.5 / 101.2: mana abilities included.
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
}
