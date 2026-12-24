use crate::ids::SHEOLDREDS_HEADCLEAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sheoldred's Headcleaver: Menace
// Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEOLDREDS_HEADCLEAVER,
        "Sheoldred's Headcleaver",
        "{3}{B}",
        &["Phyrexian", "Warrior"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::toxic(2))
}
