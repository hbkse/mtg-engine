use crate::ids::LIGNIFY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Lignify: Enchant creature
// Enchanted creature is a Treefolk with base power and toughness 0/4 and loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LIGNIFY, "Lignify", "{1}{G}", ObjectFilter::creature())
        .also_type(CardType::Kindred)
        .with_subtypes(&["Treefolk", "Aura"])
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Treefolk".to_string()]),
                set_base_pt: Some((0, 4)),
                lose_all_abilities: true,
                ..Default::default()
            },
        }))
}
