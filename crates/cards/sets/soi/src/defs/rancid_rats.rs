use crate::ids::RANCID_RATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Rancid Rats: Skulk (This creature can't be blocked by creatures with greater power.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANCID_RATS,
        "Rancid Rats",
        "{1}{B}",
        &["Zombie", "Rat"],
        1,
        1,
    )
    .with_ability(Ability::skulk())
    .with_keywords(&[Keyword::Deathtouch])
}
