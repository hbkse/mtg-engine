use crate::ids::ILLUSIONARY_FORCES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Illusionary Forces: Flying
// Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSIONARY_FORCES,
        "Illusionary Forces",
        "{3}{U}",
        &["Illusion"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cumulative_upkeep("{U}"))
}
