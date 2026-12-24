use crate::helpers::*;
use crate::ids::SLAUGHTER_CRY;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Slaughter Cry: Target creature gets +3/+0 and gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLAUGHTER_CRY, "Slaughter Cry", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 0, FirstStrike),
    )
}
