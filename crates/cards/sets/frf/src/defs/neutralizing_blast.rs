use crate::ids::NEUTRALIZING_BLAST;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Neutralizing Blast: Counter target multicolored spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEUTRALIZING_BLAST, "Neutralizing Blast", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().multicolored())],
        Effect::counter(0),
    )
}
