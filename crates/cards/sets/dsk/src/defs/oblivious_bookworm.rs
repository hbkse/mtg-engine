use crate::helpers::discard;
use crate::ids::OBLIVIOUS_BOOKWORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Oblivious Bookworm: At the beginning of your end step, you may draw a card. If you do, discard a card unless a permanent entered the battlefield face down under your control this turn or you turned a permanent face up this turn.
pub fn card() -> CardDefinition {
    let entered_face_down = Condition::Happened {
        // Rule 110.2: under your control as it entered.
        event: EventFilter::enters(ObjectFilter::permanent())
            .by(Who::You)
            .with(EventPredicate::EnteredFaceDown),
        window: Window::ThisTurn,
    };
    let turned_face_up = Condition::Happened {
        event: EventFilter::new(EventKind::TurnedFaceUp).by(Who::You),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(
        OBLIVIOUS_BOOKWORM,
        "Oblivious Bookworm",
        "{G}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::Not(Box::new(Condition::Any(vec![
                            entered_face_down,
                            turned_face_up,
                        ]))),
                        discard(1),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may draw a card. If you do, discard a card unless a permanent entered the battlefield face down under your control this turn or you turned a permanent face up this turn."),
    )
}
