use crate::ids::SCOURGE_SERVANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Scourge Servant: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_SERVANT,
        "Scourge Servant",
        "{4}{B}",
        &["Phyrexian", "Zombie"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Infect])
}
