use crate::helpers::*;
use crate::ids::WITNESS_PROTECTION;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Witness Protection: Enchant creature. Enchanted creature loses all abilities and is a green and white Citizen creature with base power and toughness 1/1 named Legitimate Businessperson.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WITNESS_PROTECTION,
        "Witness Protection",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![Creature]),
        set_subtypes: Some(strings(&["Citizen"])),
        set_colors: Some(vec![Color::Green, Color::White]),
        lose_all_abilities: true,
        set_base_pt: Some((1, 1)),
        set_name: Some("Legitimate Businessperson".into()),
        ..Default::default()
    }))
}
