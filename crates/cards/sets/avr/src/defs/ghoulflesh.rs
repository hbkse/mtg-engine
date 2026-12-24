use crate::helpers::*;
use crate::ids::GHOULFLESH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ghoulflesh: Enchant creature
// Enchanted creature gets -1/-1 and is a black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GHOULFLESH, "Ghoulflesh", "{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
        .with_ability(becomes(CharacteristicChanges {
            add_colors: vec![Color::Black],
            add_subtypes: vec!["Zombie".to_string()],
            ..Default::default()
        }))
}
