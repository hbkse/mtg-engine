use crate::ids::BLACKCLEAVE_GOBLIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Blackcleave Goblin: Haste
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACKCLEAVE_GOBLIN,
        "Blackcleave Goblin",
        "{3}{B}",
        &["Phyrexian", "Goblin", "Zombie"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste, Keyword::Infect])
}
