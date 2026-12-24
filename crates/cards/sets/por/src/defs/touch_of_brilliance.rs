use crate::ids::TOUCH_OF_BRILLIANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Touch of Brilliance: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOUCH_OF_BRILLIANCE, "Touch of Brilliance", "{3}{U}")
        .spell(vec![], Effect::draw(2))
}
