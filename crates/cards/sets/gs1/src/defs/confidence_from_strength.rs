use crate::helpers::*;
use crate::ids::CONFIDENCE_FROM_STRENGTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Confidence from Strength: Target creature gets +4/+4 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CONFIDENCE_FROM_STRENGTH,
        "Confidence from Strength",
        "{2}{G}",
    )
    .spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 4, 4, Keyword::Trample),
    )
}
