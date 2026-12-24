use crate::ids::ISAMARU_HOUND_OF_KONDA;
use mtg_engine_core::card::CardDefinition;

// Isamaru, Hound of Konda: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISAMARU_HOUND_OF_KONDA,
        "Isamaru, Hound of Konda",
        "{W}",
        &["Dog"],
        2,
        2,
    )
    .legendary()
}
