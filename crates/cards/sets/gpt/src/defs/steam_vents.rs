use crate::ids::STEAM_VENTS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Steam Vents: ({T}: Add {U} or {R}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(STEAM_VENTS, "Steam Vents")
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
