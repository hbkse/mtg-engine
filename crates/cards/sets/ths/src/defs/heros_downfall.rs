use crate::ids::HEROS_DOWNFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hero's Downfall: Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROS_DOWNFALL, "Hero's Downfall", "{1}{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::Destroy(Objects::Target(0)),
    )
}
