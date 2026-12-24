use crate::helpers::*;
use crate::ids::DISPATCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dispatch: Tap target creature.
// Metalcraft — If you control three or more artifacts, exile that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPATCH, "Dispatch", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::when(metalcraft(), Effect::exile(Objects::Target(0))),
        ]),
    )
}
