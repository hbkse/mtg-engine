use crate::ids::TALL_AS_A_BEANSTALK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Tall as a Beanstalk: Enchant creature
// Enchanted creature gets +3/+3, has reach, and is a Giant in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TALL_AS_A_BEANSTALK,
        "Tall as a Beanstalk",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Giant".into()],
            ..Default::default()
        },
    }))
}
