use crate::helpers::*;
use crate::ids::FLOWSTONE_STRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Flowstone Strike: Target creature gets +1/-1 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLOWSTONE_STRIKE, "Flowstone Strike", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 1, -1, Keyword::Haste),
    )
}
