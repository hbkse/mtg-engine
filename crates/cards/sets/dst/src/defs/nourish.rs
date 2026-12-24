use crate::ids::NOURISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nourish: You gain 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOURISH, "Nourish", "{G}{G}").spell(vec![], Effect::gain_life(6))
}
