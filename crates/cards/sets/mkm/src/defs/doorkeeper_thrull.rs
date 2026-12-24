use crate::helpers::artifact_or_creature;
use crate::ids::DOORKEEPER_THRULL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Doorkeeper Thrull: Flash
// Flying
// Artifacts and creatures entering don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOORKEEPER_THRULL,
        "Doorkeeper Thrull",
        "{1}{W}",
        &["Thrull"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    // Rule 603.2g.
    .with_ability(Ability::Static(StaticAbility::entering_doesnt_trigger(
        artifact_or_creature(),
    )))
}
