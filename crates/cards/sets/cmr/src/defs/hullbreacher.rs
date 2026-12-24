use crate::helpers::*;
use crate::ids::HULLBREACHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// Hullbreacher: Flash
// If an opponent would draw a card except the first one they draw in each of their draw steps, instead you create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    // "The first one they draw in each of their draw steps": it's their
    // turn and draw step, and they haven't drawn yet in this step (replaced
    // draws aren't draws), judged for the drawing opponent.
    let first_in_their_draw_step = Condition::All(vec![
        Condition::Not(Box::new(Condition::YourTurn)),
        Condition::DuringStep(Step::Draw),
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::drew(Who::Opponent),
            window: Window::ThisStep,
        })),
    ]);
    CardDefinition::creature(
        HULLBREACHER,
        "Hullbreacher",
        "{2}{U}",
        &["Merfolk", "Pirate"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::Opponent,
            condition: Some(Condition::Not(Box::new(first_in_their_draw_step))),
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::create_tokens(
            token("cmr", token_ids::TREASURE),
            1,
        ))),
    }))
}
