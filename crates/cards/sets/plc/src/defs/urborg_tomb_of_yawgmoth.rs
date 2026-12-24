use crate::ids::URBORG_TOMB_OF_YAWGMOTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Urborg, Tomb of Yawgmoth: Each land is a Swamp in addition to its other land types.
pub fn card() -> CardDefinition {
    CardDefinition::land(URBORG_TOMB_OF_YAWGMOTH, "Urborg, Tomb of Yawgmoth")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Swamp".into()],
                ..Default::default()
            },
        }))
}
