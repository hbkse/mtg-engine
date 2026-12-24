use crate::helpers::*;
use crate::ids::WORMFANG_NEWT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Wormfang Newt: When this creature enters, exile a land you control.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORMFANG_NEWT, "Wormfang Newt", "{1}{U}", &["Nightmare", "Salamander", "Beast"], 2, 2)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], exile_a_land_with_this()).with_text("When this creature enters, exile a land you control."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
