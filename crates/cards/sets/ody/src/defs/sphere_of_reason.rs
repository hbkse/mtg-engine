use crate::helpers::*;
use crate::ids::SPHERE_OF_REASON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sphere of Reason: If a blue source would deal damage to you, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_REASON, "Sphere of Reason", "{3}{W}")
        .with_ability(sphere(Color::Blue))
}
