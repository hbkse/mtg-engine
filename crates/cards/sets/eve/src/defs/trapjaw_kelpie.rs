use crate::ids::TRAPJAW_KELPIE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Trapjaw Kelpie: Flash
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAPJAW_KELPIE,
        "Trapjaw Kelpie",
        "{4}{G/U}{G/U}",
        &["Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::persist())
}
