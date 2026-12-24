use crate::ids::DIVINE_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divine Verdict: Destroy target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_VERDICT, "Divine Verdict", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::Destroy(Objects::Target(0)),
    )
}
