use crate::ids::CRESTED_CRAGHORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Crested Craghorn: Haste
// Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRESTED_CRAGHORN,
        "Crested Craghorn",
        "{4}{R}",
        &["Goat", "Beast"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::provoke())
}
