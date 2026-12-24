use crate::ids::TREASURE_CRUISE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Treasure Cruise: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREASURE_CRUISE, "Treasure Cruise", "{7}{U}")
        .with_keywords(&[Delve])
        .spell(vec![], Effect::draw(3))
}
