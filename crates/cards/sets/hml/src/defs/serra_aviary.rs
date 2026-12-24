use crate::ids::SERRA_AVIARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Serra Aviary: Creatures with flying get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SERRA_AVIARY, "Serra Aviary", "{3}{W}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
            1,
            1,
        ))
}
