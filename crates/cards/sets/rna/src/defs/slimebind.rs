use crate::ids::SLIMEBIND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Slimebind: Flash
// Enchant creature
// Enchanted creature gets -4/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SLIMEBIND, "Slimebind", "{1}{U}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), -4, 0))
}
