use crate::ids::FLYING_DOLPHIN_FISH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Flying Dolphin-Fish: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLYING_DOLPHIN_FISH,
        "Flying Dolphin-Fish",
        "{1}{U}",
        &["Whale", "Fish"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
