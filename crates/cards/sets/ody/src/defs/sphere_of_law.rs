use crate::helpers::*;
use crate::ids::SPHERE_OF_LAW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sphere of Law: If a red source would deal damage to you, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_LAW, "Sphere of Law", "{3}{W}")
        .with_ability(sphere(Color::Red))
}
