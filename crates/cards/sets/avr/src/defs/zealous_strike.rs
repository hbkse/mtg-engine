use crate::helpers::*;
use crate::ids::ZEALOUS_STRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Zealous Strike: Target creature gets +2/+2 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZEALOUS_STRIKE, "Zealous Strike", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 2, Keyword::FirstStrike),
    )
}
