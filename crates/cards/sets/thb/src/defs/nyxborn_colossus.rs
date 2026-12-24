use crate::ids::NYXBORN_COLOSSUS;
use mtg_engine_core::card::{CardDefinition, CardType};

// Nyxborn Colossus:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_COLOSSUS,
        "Nyxborn Colossus",
        "{3}{G}{G}{G}",
        &["Giant"],
        6,
        7,
    )
    .also_type(CardType::Enchantment)
}
