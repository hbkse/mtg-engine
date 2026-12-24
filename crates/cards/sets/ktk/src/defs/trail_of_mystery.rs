use crate::helpers::*;
use crate::ids::TRAIL_OF_MYSTERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Trail of Mystery: Whenever a face-down creature you control enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Whenever a permanent you control is turned face up, if it's a creature, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRAIL_OF_MYSTERY, "Trail of Mystery", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().face_down(true)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic),
                        1,
                        CardDestination::Hand,
                    )),
                },
            )
            .with_text("Whenever a face-down creature you control enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(creatures_you_control())),
                vec![],
                Effect::pump(Objects::Triggering, 2, 2),
            )
            .with_text("Whenever a permanent you control is turned face up, if it's a creature, it gets +2/+2 until end of turn."),
        )
}
