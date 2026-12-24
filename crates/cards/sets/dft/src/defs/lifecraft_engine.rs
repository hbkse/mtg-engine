use crate::helpers::*;
use crate::ids::LIFECRAFT_ENGINE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Lifecraft Engine: As this Vehicle enters, choose a creature type.
// Vehicle creatures you control are the chosen creature type in addition to their other types.
// Each creature you control of the chosen type other than this Vehicle gets +1/+1.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIFECRAFT_ENGINE, "Lifecraft Engine", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: creatures_you_control().subtype("Vehicle"),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
        .with_ability(Ability::anthem(
            creatures_you_control().other().chosen_type(),
            1,
            1,
        ))
        .with_ability(Ability::crew(3))
}
