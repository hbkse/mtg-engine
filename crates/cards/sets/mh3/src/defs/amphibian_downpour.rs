use crate::helpers::*;
use crate::ids::AMPHIBIAN_DOWNPOUR;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Amphibian Downpour: Flash
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies. Copies become tokens.)
// Enchant creature
// Enchanted creature loses all abilities and is a blue Frog creature with base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AMPHIBIAN_DOWNPOUR,
        "Amphibian Downpour",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::storm())
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Creature]),
        set_subtypes: Some(strings(&["Frog"])),
        set_colors: Some(vec![Color::Blue]),
        set_base_pt: Some((1, 1)),
        lose_all_abilities: true,
        ..Default::default()
    }))
}
