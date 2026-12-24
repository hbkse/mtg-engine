use crate::ids::BLOOD_MOON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Blood Moon: Nonbasic lands are Mountains.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_MOON, "Blood Moon", "{2}{R}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Mountain".into()]),
                ..Default::default()
            },
        },
    ))
}
