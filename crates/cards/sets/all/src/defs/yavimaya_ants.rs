use crate::ids::YAVIMAYA_ANTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Yavimaya Ants: Trample, haste
// Cumulative upkeep {G}{G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_ANTS,
        "Yavimaya Ants",
        "{2}{G}{G}",
        &["Insect"],
        5,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::cumulative_upkeep("{G}{G}"))
}
