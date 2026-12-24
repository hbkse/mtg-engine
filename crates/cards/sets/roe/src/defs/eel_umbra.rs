use crate::ids::EEL_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Eel Umbra: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +1/+1.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(EEL_UMBRA, "Eel Umbra", "{1}{U}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::umbra_armor())
}
