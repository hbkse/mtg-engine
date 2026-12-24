use crate::ids::DAMNING_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Damning Verdict: Destroy all creatures with no counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAMNING_VERDICT, "Damning Verdict", "{3}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().with(!Predicate::AnyCounter),
        )),
    )
}
