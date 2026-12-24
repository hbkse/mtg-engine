use crate::ids::SACRED_FOUNDRY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sacred Foundry: ({T}: Add {R} or {W}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(SACRED_FOUNDRY, "Sacred Foundry")
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
