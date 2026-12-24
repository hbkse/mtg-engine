use crate::ids::REED_RICHARDS_SMARTEST_MAN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Reed Richards, Smartest Man: Reach
// You have no maximum hand size.
// The first time you would draw a card each turn except the first card you draw during each of your draw steps, you draw four cards instead.
pub fn card() -> CardDefinition {
    // The draw being replaced is the first of your draw step: you've drawn
    // nothing yet in this step.
    let first_in_draw_step = Condition::All(vec![
        Condition::YourTurn,
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::drew(Who::You),
            window: Window::ThisStep,
        })),
    ]);
    // You've drawn a card this turn other than that one.
    let drew_another = Condition::happened_this_turn(
        EventFilter::drew(Who::You).without(EventPredicate::FirstInDrawStep),
    );
    CardDefinition::creature(
        REED_RICHARDS_SMARTEST_MAN,
        "Reed Richards, Smartest Man",
        "{5}{U}",
        &["Human", "Scientist", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    // Rule 614.11: a replacement of a draw, which is always of one card
    // (121.2), so three more are four.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::All(vec![
                Condition::Not(Box::new(first_in_draw_step)),
                Condition::Not(Box::new(drew_another)),
            ])),
            already_drawn: 0,
        },
        instead: Instead::Plus(Amount::Fixed(3)),
    }))
}
