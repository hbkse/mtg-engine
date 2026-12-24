use crate::ids::CONTAGIOUS_NIM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Contagious Nim: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONTAGIOUS_NIM,
        "Contagious Nim",
        "{2}{B}",
        &["Phyrexian", "Zombie"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Infect])
}
