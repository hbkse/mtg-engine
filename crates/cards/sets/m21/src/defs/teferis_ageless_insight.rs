use crate::ids::TEFERIS_AGELESS_INSIGHT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Teferi's Ageless Insight: If you would draw a card except the first one you draw in each of your draw steps, draw two cards instead.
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
    CardDefinition::enchantment(
        TEFERIS_AGELESS_INSIGHT,
        "Teferi's Ageless Insight",
        "{2}{U}{U}",
    )
    .legendary()
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::Not(Box::new(first_draw_step_draw))),
            already_drawn: 0,
        },
        instead: Instead::Double,
    }))
}
