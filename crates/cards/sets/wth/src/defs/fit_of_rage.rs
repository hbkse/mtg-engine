use crate::helpers::*;
use crate::ids::FIT_OF_RAGE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Fit of Rage: Target creature gets +3/+3 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIT_OF_RAGE, "Fit of Rage", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, FirstStrike),
    )
}
