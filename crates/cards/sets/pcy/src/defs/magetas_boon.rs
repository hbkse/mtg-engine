use crate::ids::MAGETAS_BOON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mageta's Boon: Flash
// Enchant creature
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MAGETAS_BOON,
        "Mageta's Boon",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
