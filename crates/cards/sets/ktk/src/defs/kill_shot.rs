use crate::ids::KILL_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kill Shot: Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KILL_SHOT, "Kill Shot", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::Destroy(Objects::Target(0)),
    )
}
