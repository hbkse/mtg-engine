use crate::ids::VENGEFUL_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Vengeful Vampire: Flying
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_VAMPIRE,
        "Vengeful Vampire",
        "{4}{B}{B}",
        &["Vampire"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::undying())
}
