use crate::helpers::*;
use crate::ids::SPHERE_OF_DUTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sphere of Duty: If a green source would deal damage to you, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_DUTY, "Sphere of Duty", "{3}{W}")
        .with_ability(sphere(Color::Green))
}
