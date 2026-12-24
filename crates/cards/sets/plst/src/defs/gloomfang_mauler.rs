use crate::ids::GLOOMFANG_MAULER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Gloomfang Mauler: Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
// Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.)
// Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOMFANG_MAULER,
        "Gloomfang Mauler",
        "{5}{B}{B}",
        &["Nightmare"],
        5,
        5,
    )
    // Printed before backup: not granted by it.
    .with_ability(Ability::typecycling("Swamp", "{2}"))
    .with_backup(2, vec![Ability::Keyword(Keyword::Menace)])
}
