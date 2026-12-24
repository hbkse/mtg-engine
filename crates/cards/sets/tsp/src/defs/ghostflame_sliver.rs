use crate::ids::GHOSTFLAME_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Ghostflame Sliver: All Slivers are colorless.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTFLAME_SLIVER,
        "Ghostflame Sliver",
        "{B}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        changes: CharacteristicChanges {
            set_colors: Some(vec![]),
            ..Default::default()
        },
    }))
}
