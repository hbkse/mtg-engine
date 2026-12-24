use crate::ids::DEDUCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Deduce: Draw a card. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEDUCE, "Deduce", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(1), Effect::investigate()]),
    )
}
