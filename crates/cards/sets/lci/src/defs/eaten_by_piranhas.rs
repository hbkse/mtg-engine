use crate::helpers::*;
use crate::ids::EATEN_BY_PIRANHAS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Eaten by Piranhas: Flash. Enchant creature. Enchanted creature loses all abilities and is a black Skeleton creature with base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EATEN_BY_PIRANHAS,
        "Eaten by Piranhas",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![Creature]),
        set_subtypes: Some(strings(&["Skeleton"])),
        set_colors: Some(vec![Color::Black]),
        lose_all_abilities: true,
        set_base_pt: Some((1, 1)),
        ..Default::default()
    }))
}
