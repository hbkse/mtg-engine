use crate::helpers::*;
use crate::ids::UNNERVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Unnerve: Each opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNNERVE, "Unnerve", "{3}{B}")
        .spell(vec![], discard_for(2, PlayerRef::EachOpponent))
}
