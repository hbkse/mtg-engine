use crate::ids::JHOVALL_QUEEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Jhovall Queen: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOVALL_QUEEN,
        "Jhovall Queen",
        "{4}{W}{W}",
        &["Cat", "Rebel"],
        4,
        7,
    )
    .with_keywords(&[Keyword::Vigilance])
}
