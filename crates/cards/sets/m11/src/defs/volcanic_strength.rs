use crate::ids::VOLCANIC_STRENGTH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Volcanic Strength: Enchant creature
// Enchanted creature gets +2/+2 and has mountainwalk.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOLCANIC_STRENGTH,
        "Volcanic Strength",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Mountainwalk))
}
