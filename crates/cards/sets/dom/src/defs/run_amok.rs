use crate::helpers::*;
use crate::ids::RUN_AMOK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Run Amok: Target attacking creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_AMOK, "Run Amok", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        pump_and_grant(0, 3, 3, Keyword::Trample),
    )
}
