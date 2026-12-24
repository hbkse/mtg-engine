use crate::helpers::*;
use crate::ids::LARGER_THAN_LIFE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Larger Than Life: Target creature gets +4/+4 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LARGER_THAN_LIFE, "Larger Than Life", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 4, 4, Trample),
    )
}
