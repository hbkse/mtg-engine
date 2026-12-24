use crate::helpers::*;
use crate::ids::SINISTER_STRENGTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sinister Strength: Enchant creature
// Enchanted creature gets +3/+1 and is black.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SINISTER_STRENGTH,
        "Sinister Strength",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
    // Rule 613.1e: "is black" replaces its other colors.
    .with_ability(becomes(CharacteristicChanges {
        set_colors: Some(vec![Color::Black]),
        ..Default::default()
    }))
}
