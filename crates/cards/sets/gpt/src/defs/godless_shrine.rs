use crate::ids::GODLESS_SHRINE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Godless Shrine: ({T}: Add {W} or {B}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(GODLESS_SHRINE, "Godless Shrine")
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
