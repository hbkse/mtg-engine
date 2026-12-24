use crate::ids::SANGRITE_BACKLASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sangrite Backlash: Enchant creature
// Enchanted creature gets +3/-3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SANGRITE_BACKLASH,
        "Sangrite Backlash",
        "{B/G}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, -3))
}
