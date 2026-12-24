use crate::helpers::*;
use crate::ids::ADAPTIVE_AUTOMATON;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Adaptive Automaton: As this creature enters, choose a creature type. This creature is the chosen type in addition to its other types. Other creatures you control of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADAPTIVE_AUTOMATON,
        "Adaptive Automaton",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self(),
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
}
