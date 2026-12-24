use crate::ids::OVERGROWN_TOMB;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Overgrown Tomb: ({T}: Add {B} or {G}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(OVERGROWN_TOMB, "Overgrown Tomb")
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
