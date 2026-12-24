use crate::ids::FEROCIOUS_ZHENG;
use mtg_engine_core::card::CardDefinition;

// Ferocious Zheng: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEROCIOUS_ZHENG,
        "Ferocious Zheng",
        "{2}{G}{G}",
        &["Cat", "Beast"],
        4,
        4,
    )
}
