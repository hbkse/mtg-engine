use crate::ids::CLIFFHAVEN_SELL_SWORD;
use mtg_engine_core::card::CardDefinition;

// Cliffhaven Sell-Sword:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIFFHAVEN_SELL_SWORD,
        "Cliffhaven Sell-Sword",
        "{1}{W}",
        &["Kor", "Warrior"],
        3,
        1,
    )
}
