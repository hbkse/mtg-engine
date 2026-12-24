use crate::helpers::*;
use crate::ids::METAL_FATIGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Metal Fatigue: Tap all artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(METAL_FATIGUE, "Metal Fatigue", "{2}{W}")
        .spell(vec![], Effect::Tap(Objects::Matching(artifact())))
}
