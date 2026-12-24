use crate::helpers::*;
use crate::ids::FANATICAL_FEVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Fanatical Fever: Target creature gets +3/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FANATICAL_FEVER, "Fanatical Fever", "{2}{G}{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(Objects::Target(0), 3, 0, Keyword::Trample),
    )
}
