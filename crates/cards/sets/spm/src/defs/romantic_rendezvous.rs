use crate::helpers::*;
use crate::ids::ROMANTIC_RENDEZVOUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Romantic Rendezvous: Discard a card, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROMANTIC_RENDEZVOUS, "Romantic Rendezvous", "{1}{R}")
        .spell(vec![], Effect::seq(vec![discard(1), Effect::draw(2)]))
}
