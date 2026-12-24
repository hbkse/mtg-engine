use crate::ids::SMITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Smite: Destroy target blocked creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMITE, "Smite", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with(Predicate::Blocked),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
