use crate::ids::BLIGHTWIDOW;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Blightwidow: Reach (This creature can block creatures with flying.)
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTWIDOW,
        "Blightwidow",
        "{3}{G}",
        &["Phyrexian", "Spider"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Infect])
}
