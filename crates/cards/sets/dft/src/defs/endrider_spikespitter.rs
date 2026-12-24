use crate::helpers::*;
use crate::ids::ENDRIDER_SPIKESPITTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Endrider Spikespitter: Reach
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDRIDER_SPIKESPITTER,
        "Endrider Spikespitter",
        "{3}{R}",
        &["Human", "Mercenary"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Max speed — At the beginning of your upkeep, exile the top card of your library. You may play that card this turn."),
    ))
}
