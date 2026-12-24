use crate::helpers::*;
use crate::ids::PETRAVARK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Petravark: When this creature enters, exile target land.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PETRAVARK, "Petravark", "{3}{R}", &["Nightmare", "Beast"], 2, 2)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![target_land()], Effect::ExileWithSource(Objects::Target(0))).with_text("When this creature enters, exile target land."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
