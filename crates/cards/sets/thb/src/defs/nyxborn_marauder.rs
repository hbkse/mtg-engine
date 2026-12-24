use crate::ids::NYXBORN_MARAUDER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Nyxborn Marauder:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_MARAUDER,
        "Nyxborn Marauder",
        "{2}{B}{B}",
        &["Minotaur"],
        4,
        3,
    )
    .also_type(CardType::Enchantment)
}
