use crate::ids::BARD_KING_OF_DALE;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Bard, King of Dale: Reach, vigilance
// If you would draw a card except the first one you draw in each of your draw steps, draw two cards instead.
// If one or more tokens would be created under your control, twice that many of those tokens are created instead.
pub fn card() -> CardDefinition {
    // The first card you draw in each of your draw steps: it's your draw
    // step and you've drawn nothing yet in this step.
    let first_draw_step_draw = Condition::All(vec![
        Condition::YourTurn,
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::drew(Who::You),
            window: Window::ThisStep,
        })),
    ]);
    CardDefinition::creature(
        BARD_KING_OF_DALE,
        "Bard, King of Dale",
        "{4}{W}{U}",
        &["Human", "Noble", "Archer"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Reach, Vigilance])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::Not(Box::new(first_draw_step_draw))),
            already_drawn: 0,
        },
        instead: Instead::Double,
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }))
}
