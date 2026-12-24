use crate::ids::HALLOWED_FOUNTAIN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Hallowed Fountain: ({T}: Add {W} or {U}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALLOWED_FOUNTAIN, "Hallowed Fountain")
        .with_subtypes(&["Plains", "Island"])
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
