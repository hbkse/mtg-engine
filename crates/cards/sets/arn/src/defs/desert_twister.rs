use crate::ids::DESERT_TWISTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Desert Twister: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESERT_TWISTER, "Desert Twister", "{4}{G}{G}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}
