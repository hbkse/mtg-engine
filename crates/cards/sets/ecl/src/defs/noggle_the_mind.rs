use crate::helpers::*;
use crate::ids::NOGGLE_THE_MIND;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Noggle the Mind: Flash
// Enchant creature
// Enchanted creature loses all abilities and is a colorless Noggle with base power and toughness 1/1. (It loses all colors and all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NOGGLE_THE_MIND,
        "Noggle the Mind",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    // Rule 205.1a: the Noggle creature type replaces its other creature
    // types (changeling's included), not its other subtypes.
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        set_colors: Some(vec![]),
        set_subtypes: Some(strings(&["Noggle"])),
        set_base_pt: Some((1, 1)),
        ..Default::default()
    }))
}
