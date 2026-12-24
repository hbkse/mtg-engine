use crate::ids::RAIDING_NIGHTSTALKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Raiding Nightstalker: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAIDING_NIGHTSTALKER,
        "Raiding Nightstalker",
        "{2}{B}",
        &["Nightstalker"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
