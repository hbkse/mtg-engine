use crate::ids::LEELA_SEVATEEM_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Leela, Sevateem Warrior: Whenever an opponent draws a card except the first one they draw in each of their draw steps, put a +1/+1 counter on Leela.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    // "The first one they draw in each of their draw steps": it's their turn
    // and draw step, and this draw is their first in the step.
    let first_in_their_draw_step = Condition::All(vec![
        Condition::Not(Box::new(Condition::YourTurn)),
        Condition::DuringStep(Step::Draw),
        Condition::AmountEquals {
            amount: Amount::CountEvents {
                event: EventFilter::drew(Who::Opponent),
                window: Window::ThisStep,
            },
            n: 1,
        },
    ]);
    CardDefinition::creature(LEELA_SEVATEEM_WARRIOR, "Leela, Sevateem Warrior", "{3}{G}", &["Human", "Warrior"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::draws(Who::Opponent, None)),
                condition: Condition::Not(Box::new(first_in_their_draw_step)),
            },
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever an opponent draws a card except the first one they draw in each of their draw steps, put a +1/+1 counter on Leela."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
