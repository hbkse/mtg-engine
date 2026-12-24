use crate::ids::RESUPPLY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Resupply: You gain 6 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESUPPLY, "Resupply", "{5}{W}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(6), Effect::draw(1)]),
    )
}
