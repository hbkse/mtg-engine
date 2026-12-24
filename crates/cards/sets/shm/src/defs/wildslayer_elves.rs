use crate::ids::WILDSLAYER_ELVES;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wildslayer Elves: Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDSLAYER_ELVES,
        "Wildslayer Elves",
        "{3}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Wither])
}
