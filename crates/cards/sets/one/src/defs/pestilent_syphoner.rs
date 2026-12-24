use crate::ids::PESTILENT_SYPHONER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Pestilent Syphoner: Flying
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTILENT_SYPHONER,
        "Pestilent Syphoner",
        "{1}{B}",
        &["Phyrexian", "Insect"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::toxic(1))
}
