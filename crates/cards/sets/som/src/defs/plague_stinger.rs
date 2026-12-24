use crate::ids::PLAGUE_STINGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plague Stinger: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_STINGER,
        "Plague Stinger",
        "{1}{B}",
        &["Phyrexian", "Insect", "Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
}
