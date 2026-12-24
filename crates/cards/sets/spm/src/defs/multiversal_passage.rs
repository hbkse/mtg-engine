use crate::ids::MULTIVERSAL_PASSAGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Multiversal Passage: As this land enters, choose a basic land type. Then you may pay 2 life. If you don't, it enters tapped.
// This land is the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::land(MULTIVERSAL_PASSAGE, "Multiversal Passage")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
        // Rule 305.7: the chosen basic land type gives it that type's mana
        // ability.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
}
