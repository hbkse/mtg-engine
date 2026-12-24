use crate::helpers::*;
use crate::ids::HELLSPUR_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Hellspur Brute: Affinity for outlaws (This spell costs {1} less to cast for each Assassin, Mercenary, Pirate, Rogue, and/or Warlock you control.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLSPUR_BRUTE,
        "Hellspur Brute",
        "{4}{R}",
        &["Minotaur", "Mercenary"],
        5,
        4,
    )
    .with_ability(Ability::Affinity(outlaws_you_control()))
    .with_keywords(&[Trample])
}
