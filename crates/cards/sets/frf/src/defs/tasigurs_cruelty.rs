use crate::helpers::*;
use crate::ids::TASIGURS_CRUELTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tasigur's Cruelty: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Each opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TASIGURS_CRUELTY, "Tasigur's Cruelty", "{5}{B}")
        .with_keywords(&[Keyword::Delve])
        .spell(vec![], discard_for(2, PlayerRef::EachOpponent))
}
