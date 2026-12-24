use crate::ids::RAVEN_WINGS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Raven Wings: Equipped creature gets +1/+0, has flying, and is a Bird in addition to its other types.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RAVEN_WINGS, "Raven Wings", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Bird".into()],
                ..Default::default()
            },
        }))
}
