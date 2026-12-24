use crate::ids::OPT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Opt: Scry 1. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPT, "Opt", "{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(1), Effect::draw(1)]))
}
