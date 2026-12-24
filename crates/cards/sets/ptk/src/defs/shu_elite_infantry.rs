use crate::ids::SHU_ELITE_INFANTRY;
use mtg_engine_core::card::CardDefinition;

// Shu Elite Infantry: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_ELITE_INFANTRY,
        "Shu Elite Infantry",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
}
