use crate::ids::STONESKIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stoneskin: Flash
// Enchant creature
// Enchanted creature gets +0/+10.
pub fn card() -> CardDefinition {
    CardDefinition::aura(STONESKIN, "Stoneskin", "{2}{W}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 10))
}
