use crate::helpers::*;
use crate::ids::WINGED_HIVE_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Winged Hive Tyrant: Flying, haste
// The Will of the Hive Mind — Other creatures you control with counters on them have flying and haste.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other().with_any_counter();
    CardDefinition::creature(
        WINGED_HIVE_TYRANT,
        "Winged Hive Tyrant",
        "{3}{U}{R}",
        &["Tyranid"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::grant(others(), Keyword::Flying))
    .with_ability(Ability::grant(others(), Keyword::Haste))
}
