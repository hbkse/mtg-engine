use crate::ids::CONCORDANT_CROSSROADS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Concordant Crossroads: All creatures have haste.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONCORDANT_CROSSROADS, "Concordant Crossroads", "{G}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Haste))
}
