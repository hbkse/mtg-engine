use crate::ids::CONSIDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Consider: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSIDER, "Consider", "{U}").spell(
        vec![],
        Effect::seq(vec![Effect::surveil(1), Effect::draw(1)]),
    )
}
