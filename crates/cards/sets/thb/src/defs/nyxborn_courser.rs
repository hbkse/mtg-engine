use crate::ids::NYXBORN_COURSER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Nyxborn Courser:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_COURSER,
        "Nyxborn Courser",
        "{1}{W}{W}",
        &["Centaur", "Scout"],
        2,
        4,
    )
    .also_type(CardType::Enchantment)
}
