use crate::ids::TAINTED_WELL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tainted Well: Enchant land
// When this Aura enters, draw a card.
// Enchanted land is a Swamp.
// Setting a basic land type replaces its land types and abilities (rule 305.7).
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TAINTED_WELL,
        "Tainted Well",
        "{2}{B}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Swamp".to_string()]),
            ..Default::default()
        },
    }))
}
