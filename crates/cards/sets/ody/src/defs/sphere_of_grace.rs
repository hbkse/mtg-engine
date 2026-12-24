use crate::helpers::*;
use crate::ids::SPHERE_OF_GRACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Sphere of Grace: If a black source would deal damage to you, prevent 2 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_GRACE, "Sphere of Grace", "{3}{W}")
        .with_ability(sphere(Color::Black))
}
