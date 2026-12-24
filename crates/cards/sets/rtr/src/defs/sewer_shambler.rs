use crate::ids::SEWER_SHAMBLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sewer Shambler: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Scavenge {2}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEWER_SHAMBLER,
        "Sewer Shambler",
        "{2}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(Ability::scavenge("{2}{B}"))
}
