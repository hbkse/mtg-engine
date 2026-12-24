use crate::ids::SPECTRAL_SHIELD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spectral Shield: Enchant creature
// Enchanted creature gets +0/+2 and can't be the target of spells.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRAL_SHIELD,
        "Spectral Shield",
        "{1}{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached(),
        spells: Some(ObjectFilter::spell()),
        abilities: None,
    }))
}
