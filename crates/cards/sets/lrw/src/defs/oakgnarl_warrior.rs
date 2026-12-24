use crate::ids::OAKGNARL_WARRIOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Oakgnarl Warrior: Vigilance, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKGNARL_WARRIOR,
        "Oakgnarl Warrior",
        "{5}{G}{G}",
        &["Treefolk", "Warrior"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
}
