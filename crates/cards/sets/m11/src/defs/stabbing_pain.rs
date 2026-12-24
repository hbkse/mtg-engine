use crate::ids::STABBING_PAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stabbing Pain: Target creature gets -1/-1 until end of turn. Tap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STABBING_PAIN, "Stabbing Pain", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -1, -1),
            Effect::Tap(Objects::Target(0)),
        ]),
    )
}
