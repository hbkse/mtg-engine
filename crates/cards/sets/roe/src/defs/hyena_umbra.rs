use crate::ids::HYENA_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hyena Umbra: Enchant creature
// Enchanted creature gets +1/+1 and has first strike.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(HYENA_UMBRA, "Hyena Umbra", "{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
        .with_ability(Ability::umbra_armor())
}
