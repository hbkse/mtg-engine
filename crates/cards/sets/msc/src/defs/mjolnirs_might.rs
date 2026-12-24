use crate::helpers::*;
use crate::ids::MJOLNIRS_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Mjölnir's Might: Mjölnir's Might deals 4 damage to target player.
// Exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MJOLNIRS_MIGHT, "Mjölnir's Might", "{3}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::damage(4, 0),
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        ]),
    )
}
