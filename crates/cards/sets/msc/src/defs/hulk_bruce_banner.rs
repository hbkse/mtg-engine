use crate::ids::HULK_BRUCE_BANNER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hulk, Bruce Banner: Trample (This creature can deal excess combat damage to the player he's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULK_BRUCE_BANNER,
        "Hulk, Bruce Banner",
        "{3}{R}{R}",
        &["Gamma", "Berserker", "Hero"],
        7,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
}
