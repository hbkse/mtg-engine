use crate::ids::STOMPING_GROUND;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Stomping Ground: ({T}: Add {R} or {G}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(STOMPING_GROUND, "Stomping Ground")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
