use crate::ids::TINE_SHRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tine Shrike: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TINE_SHRIKE,
        "Tine Shrike",
        "{3}{W}",
        &["Phyrexian", "Bird"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
}
