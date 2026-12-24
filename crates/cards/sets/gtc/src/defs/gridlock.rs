use crate::helpers::*;
use crate::ids::GRIDLOCK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gridlock: Tap X target nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIDLOCK, "Gridlock", "{X}{U}").spell(
        vec![TargetSpec::object(nonland_permanent()).exactly(Amount::X)],
        Effect::Tap(Objects::EachTarget),
    )
}
