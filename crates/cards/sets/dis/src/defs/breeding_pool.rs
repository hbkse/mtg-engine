use crate::ids::BREEDING_POOL;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Breeding Pool: ({T}: Add {G} or {U}.)
// As this land enters, you may pay 2 life. If you don't, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(BREEDING_POOL, "Breeding Pool")
        .with_subtypes(&["Forest", "Island"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::PayLifeOrEnterTapped(2),
        ))
}
