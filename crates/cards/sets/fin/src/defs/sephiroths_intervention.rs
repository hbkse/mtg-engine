use crate::ids::SEPHIROTHS_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sephiroth's Intervention: Destroy target creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        SEPHIROTHS_INTERVENTION,
        "Sephiroth's Intervention",
        "{3}{B}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
