use crate::helpers::*;
use crate::ids::SLITHERY_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{Predicate, TargetSpec};

// Slithery Stalker: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// When this creature enters, exile target green or white creature an opponent controls.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLITHERY_STALKER, "Slithery Stalker", "{1}{B}{B}", &["Nightmare", "Horror"], 1, 1)
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(opponents_creature().with(Predicate::Color(vec![Color::Green, Color::White])))], Effect::ExileWithSource(Objects::Target(0))).with_text("When this creature enters, exile target green or white creature an opponent controls."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
