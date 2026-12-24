use crate::ids::CHAPLAINS_BLESSING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Chaplain's Blessing: You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAPLAINS_BLESSING, "Chaplain's Blessing", "{W}")
        .spell(vec![], Effect::gain_life(5))
}
