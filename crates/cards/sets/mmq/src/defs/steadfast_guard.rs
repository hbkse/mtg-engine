use crate::ids::STEADFAST_GUARD;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Steadfast Guard: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_GUARD,
        "Steadfast Guard",
        "{W}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
