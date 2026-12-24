use crate::helpers::*;
use crate::ids::ICHTHYOMORPHOSIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ichthyomorphosis: Enchant creature
// Enchanted creature loses all abilities and is a blue Fish with base power and toughness 0/1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ICHTHYOMORPHOSIS,
        "Ichthyomorphosis",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_subtypes: Some(strings(&["Fish"])),
        set_colors: Some(vec![Color::Blue]),
        set_base_pt: Some((0, 1)),
        lose_all_abilities: true,
        ..Default::default()
    }))
}
