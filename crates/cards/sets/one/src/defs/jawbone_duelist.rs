use crate::ids::JAWBONE_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jawbone Duelist: Double strike
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAWBONE_DUELIST,
        "Jawbone Duelist",
        "{1}{W}",
        &["Phyrexian", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::toxic(1))
}
