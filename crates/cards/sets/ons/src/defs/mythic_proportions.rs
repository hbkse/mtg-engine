use crate::ids::MYTHIC_PROPORTIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Mythic Proportions: Enchant creature
// Enchanted creature gets +8/+8 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MYTHIC_PROPORTIONS,
        "Mythic Proportions",
        "{4}{G}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 8, 8))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
