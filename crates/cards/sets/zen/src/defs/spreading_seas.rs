use crate::ids::SPREADING_SEAS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spreading Seas: Enchant land. When this Aura enters, draw a card. Enchanted land is an Island.
// Setting a land's subtype to a basic land type replaces its land
// types and rules-text abilities (rule 305.7).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPREADING_SEAS,
        "Spreading Seas",
        "{1}{U}",
        ObjectFilter::permanent().with_type(mtg_engine_core::card::CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Island".to_string()]),
            ..Default::default()
        },
    }))
}
