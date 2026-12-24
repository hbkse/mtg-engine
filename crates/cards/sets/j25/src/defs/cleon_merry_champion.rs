use crate::helpers::*;
use crate::ids::CLEON_MERRY_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;

// Cleon, Merry Champion: Double strike
// Heroic — Whenever you cast a spell that targets Cleon, exile the top card of your library. You may play that card until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEON_MERRY_CHAMPION,
        "Cleon, Merry Champion",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Heroic — Whenever you cast a spell that targets Cleon, exile the top card of your library. You may play that card until the end of your next turn."),
    )
}
