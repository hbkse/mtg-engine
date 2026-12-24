use crate::helpers::*;
use crate::ids::FROGIFY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Frogify: Enchant creature
// Enchanted creature loses all abilities and is a blue Frog creature with base power and toughness 1/1. (It loses all other card types and creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(FROGIFY, "Frogify", "{1}{U}", ObjectFilter::creature()).with_ability(
        becomes(CharacteristicChanges {
            set_types: Some(vec![CardType::Creature]),
            set_subtypes: Some(strings(&["Frog"])),
            set_colors: Some(vec![Color::Blue]),
            set_base_pt: Some((1, 1)),
            lose_all_abilities: true,
            ..Default::default()
        }),
    )
}
