use crate::ids::BOGGART_RAM_GANG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Boggart Ram-Gang: Haste
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_RAM_GANG,
        "Boggart Ram-Gang",
        "{R/G}{R/G}{R/G}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste, Keyword::Wither])
}
