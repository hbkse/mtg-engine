use crate::helpers::*;
use crate::ids::PRYING_EYES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prying Eyes: Draw four cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRYING_EYES, "Prying Eyes", "{4}{U}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(4), discard(2)]))
}
