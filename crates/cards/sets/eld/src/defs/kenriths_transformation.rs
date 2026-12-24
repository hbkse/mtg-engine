use crate::helpers::*;
use crate::ids::KENRITHS_TRANSFORMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kenrith's Transformation: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature loses all abilities and is a green Elk creature with base power and toughness 3/3. (It loses all other card types and creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KENRITHS_TRANSFORMATION,
        "Kenrith's Transformation",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Creature]),
        set_subtypes: Some(strings(&["Elk"])),
        set_colors: Some(vec![Color::Green]),
        lose_all_abilities: true,
        set_base_pt: Some((3, 3)),
        ..Default::default()
    }))
}
