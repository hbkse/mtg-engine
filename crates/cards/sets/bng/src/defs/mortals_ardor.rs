use crate::helpers::*;
use crate::ids::MORTALS_ARDOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Mortal's Ardor: Target creature gets +1/+1 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MORTALS_ARDOR, "Mortal's Ardor", "{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 1, 1, Keyword::Lifelink),
    )
}
