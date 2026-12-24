use crate::helpers::*;
use crate::ids::FRIGHTCRAWLER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Frightcrawler: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRIGHTCRAWLER, "Frightcrawler", "{1}{B}", &["Horror"], 1, 1)
        .with_keywords(&[Keyword::Fear])
        .with_ability(threshold_pump(2, 2))
        .with_ability(threshold_cant_block())
}
