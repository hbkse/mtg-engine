use crate::ids::SHRIEK_RAPTOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shriek Raptor: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEK_RAPTOR,
        "Shriek Raptor",
        "{3}{W}{W}",
        &["Phyrexian", "Bird"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
}
