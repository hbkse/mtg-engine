use crate::helpers::*;
use crate::ids::ROOTPATH_PURIFIER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Rootpath Purifier: Lands you control and land cards in your library are basic.
pub fn card() -> CardDefinition {
    let basic = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: filter.with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_supertypes: vec![Supertype::Basic],
                ..Default::default()
            },
        })
    };
    CardDefinition::creature(
        ROOTPATH_PURIFIER,
        "Rootpath Purifier",
        "{3}{G}",
        &["Elf", "Druid"],
        3,
        4,
    )
    .with_ability(basic(ObjectFilter::permanent().you_control()))
    .with_ability(basic(ObjectFilter::card_in_library().you_own()))
}
