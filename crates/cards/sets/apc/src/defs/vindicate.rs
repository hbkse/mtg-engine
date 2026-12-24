use crate::ids::VINDICATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vindicate: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VINDICATE, "Vindicate", "{1}{W}{B}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}
