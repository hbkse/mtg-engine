use crate::ids::REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rebuke: Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBUKE, "Rebuke", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::Destroy(Objects::Target(0)),
    )
}
