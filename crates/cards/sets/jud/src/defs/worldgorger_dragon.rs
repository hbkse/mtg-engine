use crate::helpers::*;
use crate::ids::WORLDGORGER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Worldgorger Dragon: Flying, trample
// When this creature enters, exile all other permanents you control.
// When this creature leaves the battlefield, return the exiled cards to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORLDGORGER_DRAGON, "Worldgorger Dragon", "{3}{R}{R}{R}", &["Nightmare", "Dragon"], 7, 7)
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ExileWithSource(Objects::Matching(ObjectFilter::permanent().you_control().other()))).with_text("When this creature enters, exile all other permanents you control."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled cards to the battlefield under their owners' control."))
}
