use crate::ids::EVIL_PRESENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Evil Presence: Enchant land
// Enchanted land is a Swamp.
// Setting a land's subtype to a basic land type replaces its land types
// and rules-text abilities (rule 305.7).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EVIL_PRESENCE,
        "Evil Presence",
        "{B}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Swamp".to_string()]),
            ..Default::default()
        },
    }))
}
