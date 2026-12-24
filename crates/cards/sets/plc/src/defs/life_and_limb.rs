use crate::ids::LIFE_AND_LIMB;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Life and Limb: All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to their other types. (They're affected by summoning sickness.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFE_AND_LIMB, "Life and Limb", "{3}{G}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().subtype("Forest"),
                ObjectFilter::permanent().subtype("Saproling"),
            ]),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature, CardType::Land],
                add_subtypes: vec!["Saproling".into(), "Forest".into()],
                set_colors: Some(vec![Color::Green]),
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }),
    )
}
