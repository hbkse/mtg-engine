use crate::ids::FURNACE_HOST_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;

// Furnace Host Charger: Haste
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_HOST_CHARGER,
        "Furnace Host Charger",
        "{5}{R}",
        &["Phyrexian", "Giant"],
        5,
        5,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
