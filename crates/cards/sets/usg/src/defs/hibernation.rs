use crate::ids::HIBERNATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hibernation: Return all green permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIBERNATION, "Hibernation", "{2}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent().color(Color::Green),
        )),
    )
}
