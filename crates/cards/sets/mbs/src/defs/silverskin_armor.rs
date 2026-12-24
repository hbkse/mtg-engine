use crate::ids::SILVERSKIN_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Silverskin Armor: Equipped creature gets +1/+1 and is an artifact in addition to its other types.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SILVERSKIN_ARMOR, "Silverskin Armor", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        // Rule 205.1b: adds a type (layer 4).
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        }))
}
