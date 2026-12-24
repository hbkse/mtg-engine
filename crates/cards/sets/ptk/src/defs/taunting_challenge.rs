use crate::ids::TAUNTING_CHALLENGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Taunting Challenge: All creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAUNTING_CHALLENGE, "Taunting Challenge", "{1}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::must_block(
            Objects::Matching(ObjectFilter::creature()),
            Objects::Target(0),
        ),
    )
}
