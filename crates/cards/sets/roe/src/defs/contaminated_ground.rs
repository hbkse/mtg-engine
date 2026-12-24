use crate::helpers::*;
use crate::ids::CONTAMINATED_GROUND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Contaminated Ground: Enchant land
// Enchanted land is a Swamp.
// Whenever enchanted land becomes tapped, its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONTAMINATED_GROUND,
        "Contaminated Ground",
        "{1}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    // Rule 305.7: setting a land's subtype to a basic land type replaces its
    // land types and rules-text abilities.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Swamp".to_string()]),
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            lose(2, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted land becomes tapped, its controller loses 2 life."),
    )
}
