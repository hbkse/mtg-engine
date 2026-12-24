use crate::ids::NYLEAS_PRESENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nylea's Presence: Enchant land
// When this Aura enters, draw a card.
// Enchanted land is every basic land type in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NYLEAS_PRESENCE,
        "Nylea's Presence",
        "{1}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_subtypes: ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ..Default::default()
        },
    }))
}
