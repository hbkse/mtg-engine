use crate::ids::TEMPLE_GARDEN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Temple Garden: ({T}: Add {G} or {W}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEMPLE_GARDEN, "Temple Garden")
        .with_subtypes(&["Forest", "Plains"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
