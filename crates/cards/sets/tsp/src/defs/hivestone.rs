use crate::helpers::*;
use crate::ids::HIVESTONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Hivestone: Creatures you control are Slivers in addition to their other creature types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HIVESTONE, "Hivestone", "{2}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: creatures_you_control(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Sliver".to_string()],
                ..Default::default()
            },
        },
    ))
}
