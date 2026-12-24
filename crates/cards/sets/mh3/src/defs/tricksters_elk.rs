use crate::helpers::*;
use crate::ids::TRICKSTERS_ELK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;

// Trickster's Elk: Bestow {1}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature loses all abilities and is a green Elk creature with base power and toughness 3/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRICKSTERS_ELK, "Trickster's Elk", "{2}{G}", &["Elk"], 3, 3)
        .also_type(CardType::Enchantment)
        .bestow("{1}{G}")
        .with_ability(becomes(CharacteristicChanges {
            set_types: Some(vec![CardType::Creature]),
            set_subtypes: Some(strings(&["Elk"])),
            set_colors: Some(vec![Color::Green]),
            lose_all_abilities: true,
            set_base_pt: Some((3, 3)),
            ..Default::default()
        }))
}
