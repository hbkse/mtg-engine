use crate::helpers::*;
use crate::ids::WRENNS_RESOLVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Wrenn's Resolve: Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRENNS_RESOLVE, "Wrenn's Resolve", "{1}{R}")
        .spell(vec![], may_play_top(2, None, PlayUntil::EndOfYourNextTurn))
}
