use crate::ids::ALLURING_SCENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alluring Scent: All creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALLURING_SCENT, "Alluring Scent", "{1}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::must_block(
            Objects::Matching(ObjectFilter::creature()),
            Objects::Target(0),
        ),
    )
}
