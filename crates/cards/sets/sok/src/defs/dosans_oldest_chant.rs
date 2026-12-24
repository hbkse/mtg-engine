use crate::ids::DOSANS_OLDEST_CHANT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dosan's Oldest Chant: You gain 6 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOSANS_OLDEST_CHANT, "Dosan's Oldest Chant", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(6), Effect::draw(1)]),
    )
}
