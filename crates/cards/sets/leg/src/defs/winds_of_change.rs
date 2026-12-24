use crate::helpers::each_player_reshuffles_their_hand;
use crate::ids::WINDS_OF_CHANGE;
use mtg_engine_core::card::CardDefinition;

// Winds of Change: Each player shuffles the cards from their hand into their library, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINDS_OF_CHANGE, "Winds of Change", "{R}")
        .spell(vec![], each_player_reshuffles_their_hand())
}
