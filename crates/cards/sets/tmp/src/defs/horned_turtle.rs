use crate::ids::HORNED_TURTLE;
use mtg_engine_core::card::CardDefinition;

// Horned Turtle: vanilla 1/4.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNED_TURTLE, "Horned Turtle", "{2}{U}", &["Turtle"], 1, 4)
}
