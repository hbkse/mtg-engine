use crate::ids::ETHEREAL_AMBUSH;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ethereal Ambush: Manifest the top two cards of your library. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ETHEREAL_AMBUSH, "Ethereal Ambush", "{3}{G}{U}")
        .spell(vec![], Effect::manifest_top(2))
}
