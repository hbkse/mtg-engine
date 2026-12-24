use crate::helpers::*;
use crate::ids::SANGRITE_SURGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Sangrite Surge: Target creature gets +3/+3 and gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SANGRITE_SURGE, "Sangrite Surge", "{4}{R}{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, Keyword::DoubleStrike),
    )
}
