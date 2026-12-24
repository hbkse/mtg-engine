use crate::helpers::*;
use crate::ids::SCREAMING_FURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Screaming Fury: Target creature gets +5/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCREAMING_FURY, "Screaming Fury", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 5, 0, Keyword::Haste),
    )
}
