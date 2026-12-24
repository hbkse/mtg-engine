use crate::ids::WEIGHT_OF_THE_UNDERWORLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Weight of the Underworld: Enchant creature
// Enchanted creature gets -3/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WEIGHT_OF_THE_UNDERWORLD,
        "Weight of the Underworld",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, -2))
}
