use crate::ids::VIBRANT_OUTBURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vibrant Outburst: Vibrant Outburst deals 3 damage to any target. Tap up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIBRANT_OUTBURST, "Vibrant Outburst", "{U}{R}").spell(
        vec![
            TargetSpec::any_target(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![Effect::damage(3, 0), Effect::Tap(Objects::Target(1))]),
    )
}
