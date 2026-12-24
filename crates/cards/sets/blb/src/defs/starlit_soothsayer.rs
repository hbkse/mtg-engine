use crate::helpers::*;
use crate::ids::STARLIT_SOOTHSAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Starlit Soothsayer: Flying
// At the beginning of your end step, if you gained or lost life this turn, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARLIT_SOOTHSAYER,
        "Starlit Soothsayer",
        "{2}{B}",
        &["Bat", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Any(vec![
                gained_life_this_turn(),
                Condition::happened_this_turn(EventFilter::life_lost(Who::You)),
            ]),
            vec![],
            Effect::surveil(1),
        )
        .with_text(
            "At the beginning of your end step, if you gained or lost life this turn, surveil 1.",
        ),
    )
}
