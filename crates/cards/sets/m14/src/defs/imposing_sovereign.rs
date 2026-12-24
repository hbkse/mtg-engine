use crate::ids::IMPOSING_SOVEREIGN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Imposing Sovereign: Creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPOSING_SOVEREIGN,
        "Imposing Sovereign",
        "{1}{W}",
        &["Human", "Noble"],
        2,
        1,
    )
    // Rule 614.1c: a replacement effect on how they enter.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::creature().opponent_controls(),
    }))
}
