use crate::ids::FEEBLENESS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Feebleness: Flash
// Enchant creature
// Enchanted creature gets -2/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FEEBLENESS, "Feebleness", "{1}{B}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -1))
}
