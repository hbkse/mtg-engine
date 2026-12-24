use crate::ids::SUN_SENTINEL;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Sun Sentinel: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_SENTINEL,
        "Sun Sentinel",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
