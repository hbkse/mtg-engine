use crate::ids::TORPOR_DUST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Torpor Dust: Flash
// Enchant creature
// Enchanted creature gets -3/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TORPOR_DUST,
        "Torpor Dust",
        "{2}{U/B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
}
