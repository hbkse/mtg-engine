use crate::ids::ICHORSPIT_BASILISK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ichorspit Basilisk: Deathtouch
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHORSPIT_BASILISK,
        "Ichorspit Basilisk",
        "{2}{G}",
        &["Phyrexian", "Basilisk"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::toxic(1))
}
