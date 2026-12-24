use crate::helpers::*;
use crate::ids::SECRET_PLANS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Secret Plans: Face-down creatures you control get +0/+1.
// Whenever a permanent you control is turned face up, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SECRET_PLANS, "Secret Plans", "{G}{U}")
        .with_ability(Ability::anthem(
            creatures_you_control().face_down(true),
            0,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(ObjectFilter::permanent().you_control()),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a permanent you control is turned face up, draw a card."),
        )
}
