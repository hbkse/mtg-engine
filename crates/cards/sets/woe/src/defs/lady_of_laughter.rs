use crate::helpers::*;
use crate::ids::LADY_OF_LAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Lady of Laughter: Flying
// Celebration — At the beginning of your end step, if two or more nonland permanents entered the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_OF_LAUGHTER,
        "Lady of Laughter",
        "{3}{W}{W}",
        &["Faerie", "Noble"],
        4,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            celebration(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Celebration — At the beginning of your end step, if two or more nonland permanents entered the battlefield under your control this turn, draw a card."),
    )
}
