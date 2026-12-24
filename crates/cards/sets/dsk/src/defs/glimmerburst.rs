use crate::helpers::*;
use crate::ids::GLIMMERBURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Glimmerburst: Draw two cards. Create a 1/1 white Glimmer enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLIMMERBURST, "Glimmerburst", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(2), create_glimmer()]))
}
