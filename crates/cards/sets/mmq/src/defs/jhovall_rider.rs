use crate::ids::JHOVALL_RIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Jhovall Rider: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOVALL_RIDER,
        "Jhovall Rider",
        "{4}{W}",
        &["Human", "Rebel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
