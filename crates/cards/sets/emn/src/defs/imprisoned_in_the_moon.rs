use crate::helpers::*;
use crate::ids::IMPRISONED_IN_THE_MOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Imprisoned in the Moon: Enchant creature, land, or planeswalker. Enchanted permanent is a colorless land with "{T}: Add {C}" and loses all other card types and abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IMPRISONED_IN_THE_MOON,
        "Imprisoned in the Moon",
        "{2}{U}",
        ObjectFilter::permanent().any_type(&[Creature, Land, Planeswalker]),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![Land]),
        set_subtypes: Some(vec![]),
        set_colors: Some(vec![]),
        lose_all_abilities: true,
        add_abilities: vec![Ability::tap_for_mana(Colorless)],
        ..Default::default()
    }))
}
