use crate::ids::ROOTWATER_COMMANDO;
use mtg_engine_core::ability::Keyword::Islandwalk;
use mtg_engine_core::card::CardDefinition;

// Rootwater Commando: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_COMMANDO,
        "Rootwater Commando",
        "{2}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_keywords(&[Islandwalk])
}
