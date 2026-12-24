use crate::ids::SEAS_CLAIM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Sea's Claim: Enchant land
// Enchanted land is an Island.
// Setting a land's subtype to a basic land type replaces its land types
// and rules-text abilities (rule 305.7).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SEAS_CLAIM,
        "Sea's Claim",
        "{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Island".to_string()]),
            ..Default::default()
        },
    }))
}
