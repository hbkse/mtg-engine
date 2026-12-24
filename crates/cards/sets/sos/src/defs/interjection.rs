use crate::helpers::*;
use crate::ids::INTERJECTION;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Interjection: Target creature gets +2/+2 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTERJECTION, "Interjection", "{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 2, FirstStrike),
    )
}
