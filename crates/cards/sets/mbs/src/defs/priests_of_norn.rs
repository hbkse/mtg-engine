use crate::ids::PRIESTS_OF_NORN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Priests of Norn: Vigilance
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIESTS_OF_NORN,
        "Priests of Norn",
        "{2}{W}",
        &["Phyrexian", "Cleric"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Infect])
}
