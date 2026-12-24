use crate::helpers::*;
use crate::ids::FURIOUS_RESISTANCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furious Resistance: Target blocking creature gets +3/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FURIOUS_RESISTANCE, "Furious Resistance", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        pump_and_grant(0, 3, 0, Keyword::FirstStrike),
    )
}
