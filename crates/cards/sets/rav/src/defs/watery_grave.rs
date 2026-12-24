use crate::ids::WATERY_GRAVE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Watery Grave: ({T}: Add {U} or {B}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(WATERY_GRAVE, "Watery Grave")
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
