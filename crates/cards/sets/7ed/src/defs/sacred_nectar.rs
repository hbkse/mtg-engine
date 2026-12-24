use crate::ids::SACRED_NECTAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sacred Nectar: You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SACRED_NECTAR, "Sacred Nectar", "{1}{W}")
        .spell(vec![], Effect::gain_life(4))
}
