use crate::ids::VIASHINO_RACKETEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Viashino Racketeer: When this creature enters, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_RACKETEER,
        "Viashino Racketeer",
        "{2}{R}",
        &["Lizard", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(1)),
                },
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::discarded(Who::You),
                        window: Window::ThisResolution,
                    },
                    Effect::draw(1),
                ),
            ])),
        })
        .with_text("When this creature enters, you may discard a card. If you do, draw a card."),
    )
}
