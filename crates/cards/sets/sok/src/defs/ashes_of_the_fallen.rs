use crate::helpers::*;
use crate::ids::ASHES_OF_THE_FALLEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Ashes of the Fallen: As this artifact enters, choose a creature type.
// Each creature card in your graveyard has the chosen creature type in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASHES_OF_THE_FALLEN, "Ashes of the Fallen", "{2}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: creature_card_in_your_graveyard(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
}
