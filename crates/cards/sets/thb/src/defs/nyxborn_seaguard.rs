use crate::ids::NYXBORN_SEAGUARD;
use mtg_engine_core::card::{CardDefinition, CardType};

// Nyxborn Seaguard:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_SEAGUARD,
        "Nyxborn Seaguard",
        "{2}{U}{U}",
        &["Merfolk", "Soldier"],
        2,
        5,
    )
    .also_type(CardType::Enchantment)
}
