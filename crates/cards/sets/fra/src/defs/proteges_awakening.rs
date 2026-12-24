use crate::ids::PROTEGES_AWAKENING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Protege's Awakening: Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROTEGES_AWAKENING, "Protege's Awakening", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::empower_jace(6), Effect::draw(1)]),
    )
}
