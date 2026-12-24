use crate::ids::STRANGLEROOT_GEIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Strangleroot Geist: Haste
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRANGLEROOT_GEIST,
        "Strangleroot Geist",
        "{G}{G}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::undying())
}
