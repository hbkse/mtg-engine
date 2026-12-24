use crate::helpers::*;
use crate::ids::CHASE_STEIN_RUNAWAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Chase Stein, Runaway: {T}, Discard a card: Exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHASE_STEIN_RUNAWAY, "Chase Stein, Runaway", "{1}{R}", &["Human", "Hero"], 2, 2)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("{T}, Discard a card: Exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
