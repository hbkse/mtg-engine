use crate::ids::BLOOD_CRYPT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Blood Crypt: ({T}: Add {B} or {R}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLOOD_CRYPT, "Blood Crypt")
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
