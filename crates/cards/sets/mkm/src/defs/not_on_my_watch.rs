use crate::ids::NOT_ON_MY_WATCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Not on My Watch: Exile target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOT_ON_MY_WATCH, "Not on My Watch", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::exile(Objects::Target(0)),
    )
}
