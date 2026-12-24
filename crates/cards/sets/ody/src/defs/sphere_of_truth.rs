use crate::helpers::*;
use crate::ids::SPHERE_OF_TRUTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sphere of Truth: If a white source would deal damage to you, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_TRUTH, "Sphere of Truth", "{3}{W}")
        .with_ability(sphere(Color::White))
}
