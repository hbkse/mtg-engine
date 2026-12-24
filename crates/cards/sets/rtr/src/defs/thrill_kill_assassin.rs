use crate::ids::THRILL_KILL_ASSASSIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Thrill-Kill Assassin: Deathtouch
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRILL_KILL_ASSASSIN,
        "Thrill-Kill Assassin",
        "{1}{B}",
        &["Human", "Assassin"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .unleash()
}
