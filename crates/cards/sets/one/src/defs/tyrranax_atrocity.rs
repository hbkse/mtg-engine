use crate::ids::TYRRANAX_ATROCITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Tyrranax Atrocity: Haste
// Toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRRANAX_ATROCITY,
        "Tyrranax Atrocity",
        "{3}{G}{G}",
        &["Phyrexian", "Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::toxic(3))
}
