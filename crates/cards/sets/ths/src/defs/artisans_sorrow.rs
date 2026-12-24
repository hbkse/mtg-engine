use crate::helpers::*;
use crate::ids::ARTISANS_SORROW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Artisan's Sorrow: Destroy target artifact or enchantment. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTISANS_SORROW, "Artisan's Sorrow", "{3}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(2)]),
    )
}
