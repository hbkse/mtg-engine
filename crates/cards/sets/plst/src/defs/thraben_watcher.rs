use crate::helpers::*;
use crate::ids::THRABEN_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Thraben Watcher: Flying, vigilance
// Other nontoken creatures you control get +1/+1 and have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_WATCHER,
        "Thraben Watcher",
        "{2}{W}{W}",
        &["Angel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::anthem(
        creatures_you_control().other().token(false),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().other().token(false),
        Keyword::Vigilance,
    ))
}
