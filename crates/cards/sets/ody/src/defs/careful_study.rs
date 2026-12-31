use crate::helpers::*;
use crate::ids::CAREFUL_STUDY;
use mtg_engine_core::card::CardDefinition;

// Careful Study: Draw two cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAREFUL_STUDY, "Careful Study", "{U}")
        .spell(vec![], draw_then_discard(2, 2))
}
