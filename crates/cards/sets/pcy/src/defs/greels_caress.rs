use crate::ids::GREELS_CARESS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Greel's Caress: Flash
// Enchant creature
// Enchanted creature gets -3/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GREELS_CARESS,
        "Greel's Caress",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
}
