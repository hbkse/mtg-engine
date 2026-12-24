use crate::ids::CLUTCH_OF_UNDEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Clutch of Undeath: Enchant creature
// Enchanted creature gets +3/+3 as long as it's a Zombie. Otherwise, it gets -3/-3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLUTCH_OF_UNDEATH,
        "Clutch of Undeath",
        "{3}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached().subtype("Zombie"),
        3,
        3,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::attached().not_subtype("Zombie"),
        -3,
        -3,
    ))
}
