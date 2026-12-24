use crate::ids::RAGING_GOBLIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Raging Goblin: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_GOBLIN,
        "Raging Goblin",
        "{R}",
        &["Goblin", "Berserker"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
}
