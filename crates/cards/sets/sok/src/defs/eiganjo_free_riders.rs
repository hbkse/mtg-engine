use crate::helpers::*;
use crate::ids::EIGANJO_FREE_RIDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Eiganjo Free-Riders: Flying
// At the beginning of your upkeep, return a white creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EIGANJO_FREE_RIDERS, "Eiganjo Free-Riders", "{3}{W}", &["Human", "Soldier"], 3, 4)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], return_one_of_yours(creatures_you_control().color(Color::White))).with_text("At the beginning of your upkeep, return a white creature you control to its owner's hand."))
}
