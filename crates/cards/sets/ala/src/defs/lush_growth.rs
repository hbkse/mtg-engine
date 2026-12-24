use crate::ids::LUSH_GROWTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Lush Growth: Enchant land
// Enchanted land is a Mountain, Forest, and Plains.
// Setting a land's subtype to a basic land type replaces its land types and rules-text abilities (rule 305.7).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LUSH_GROWTH,
        "Lush Growth",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec![
                "Mountain".to_string(),
                "Forest".to_string(),
                "Plains".to_string(),
            ]),
            ..Default::default()
        },
    }))
}
