use crate::helpers::*;
use crate::ids::THOUGHTFLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thoughtflare: Draw four cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHTFLARE, "Thoughtflare", "{3}{U}{R}")
        .spell(vec![], Effect::seq(vec![Effect::draw(4), discard(2)]))
}
