use crate::ids::ANGELS_MERCY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Angel's Mercy: You gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELS_MERCY, "Angel's Mercy", "{2}{W}{W}")
        .spell(vec![], Effect::gain_life(7))
}
