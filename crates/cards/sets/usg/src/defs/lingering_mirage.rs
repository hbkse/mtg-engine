use crate::ids::LINGERING_MIRAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Lingering Mirage: Enchant land
// Enchanted land is an Island.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LINGERING_MIRAGE,
        "Lingering Mirage",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    // Rule 305.7.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Island".into()]),
            ..Default::default()
        },
    }))
    .with_ability(Ability::cycling("{2}"))
}
