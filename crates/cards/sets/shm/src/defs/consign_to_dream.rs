use crate::ids::CONSIGN_TO_DREAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Consign to Dream: Return target permanent to its owner's hand. If that permanent is red or green, put it on top of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSIGN_TO_DREAM, "Consign to Dream", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::If {
            condition: Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .color(Color::Red)
                    .color(Color::Green),
            },
            then: Box::new(Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            }),
            otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
        },
    )
}
