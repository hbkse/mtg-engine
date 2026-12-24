use crate::ids::VORSTCLAW;
use mtg_engine_core::card::CardDefinition;

// Vorstclaw: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORSTCLAW,
        "Vorstclaw",
        "{4}{G}{G}",
        &["Elemental", "Horror"],
        7,
        7,
    )
}
