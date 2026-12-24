use crate::ids::HARBINGER_OF_THE_SEAS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Harbinger of the Seas: Nonbasic lands are Islands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBINGER_OF_THE_SEAS,
        "Harbinger of the Seas",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    // Rule 305.7: they lose their other land types and abilities.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Island".into()]),
            ..Default::default()
        },
    }))
}
