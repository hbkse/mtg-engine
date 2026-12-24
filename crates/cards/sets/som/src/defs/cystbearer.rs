use crate::ids::CYSTBEARER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cystbearer: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYSTBEARER,
        "Cystbearer",
        "{2}{G}",
        &["Phyrexian", "Beast"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Infect])
}
