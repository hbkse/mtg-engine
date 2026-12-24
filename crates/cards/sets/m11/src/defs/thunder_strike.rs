use crate::helpers::*;
use crate::ids::THUNDER_STRIKE;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Thunder Strike: Target creature gets +2/+0 and gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDER_STRIKE, "Thunder Strike", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 0, FirstStrike),
    )
}
