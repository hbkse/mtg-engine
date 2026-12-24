use crate::ids::SLUICEWAY_SCORPION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sluiceway Scorpion: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Scavenge {1}{B}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUICEWAY_SCORPION,
        "Sluiceway Scorpion",
        "{2}{B}{G}",
        &["Scorpion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::scavenge("{1}{B}{G}"))
}
