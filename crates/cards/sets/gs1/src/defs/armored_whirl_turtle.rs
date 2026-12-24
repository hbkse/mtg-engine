use crate::ids::ARMORED_WHIRL_TURTLE;
use mtg_engine_core::card::CardDefinition;

// Armored Whirl Turtle: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_WHIRL_TURTLE,
        "Armored Whirl Turtle",
        "{2}{U}",
        &["Turtle"],
        0,
        5,
    )
}
