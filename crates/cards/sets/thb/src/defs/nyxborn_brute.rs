use crate::ids::NYXBORN_BRUTE;
use mtg_engine_core::card::{CardDefinition, CardType};

// Nyxborn Brute:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_BRUTE,
        "Nyxborn Brute",
        "{3}{R}{R}",
        &["Cyclops"],
        7,
        3,
    )
    .also_type(CardType::Enchantment)
}
