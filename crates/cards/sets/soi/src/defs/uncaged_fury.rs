use crate::helpers::*;
use crate::ids::UNCAGED_FURY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Uncaged Fury: Target creature gets +1/+1 and gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNCAGED_FURY, "Uncaged Fury", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 1, 1, DoubleStrike),
    )
}
