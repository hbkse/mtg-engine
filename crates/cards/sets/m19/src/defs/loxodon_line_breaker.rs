use crate::ids::LOXODON_LINE_BREAKER;
use mtg_engine_core::card::CardDefinition;

// Loxodon Line Breaker: (vanilla)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_LINE_BREAKER,
        "Loxodon Line Breaker",
        "{2}{W}",
        &["Elephant", "Soldier"],
        3,
        2,
    )
}
