use crate::ids::COUNSEL_OF_THE_SORATAMI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Counsel of the Soratami: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COUNSEL_OF_THE_SORATAMI, "Counsel of the Soratami", "{2}{U}")
        .spell(vec![], Effect::draw(2))
}
