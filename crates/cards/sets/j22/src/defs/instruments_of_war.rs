use crate::helpers::*;
use crate::ids::INSTRUMENTS_OF_WAR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;

// Instruments of War: Flash
// As this artifact enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSTRUMENTS_OF_WAR, "Instruments of War", "{4}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(creatures_you_control().chosen_type(), 1, 1))
}
