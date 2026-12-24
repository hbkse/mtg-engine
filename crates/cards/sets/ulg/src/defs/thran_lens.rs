use crate::ids::THRAN_LENS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Thran Lens: All permanents are colorless.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_LENS, "Thran Lens", "{2}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![]),
                ..Default::default()
            },
        },
    ))
}
