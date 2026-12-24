use crate::helpers::*;
use crate::ids::DEEP_FREEZE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Deep Freeze: Enchant creature
// Enchanted creature has base power and toughness 0/4, has defender, loses all other abilities, and is a blue Wall in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEEP_FREEZE,
        "Deep Freeze",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_base_pt: Some((0, 4)),
        lose_all_abilities: true,
        add_abilities: vec![Ability::Keyword(Keyword::Defender)],
        add_colors: vec![Color::Blue],
        add_subtypes: vec!["Wall".to_string()],
        ..Default::default()
    }))
}
