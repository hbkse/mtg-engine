use crate::ids::GODS_HALL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Gods' Hall Guardian: Vigilance
// Foretell {3}{W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODS_HALL_GUARDIAN,
        "Gods' Hall Guardian",
        "{5}{W}",
        &["Cat"],
        3,
        6,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::foretell("{3}{W}"))
}
