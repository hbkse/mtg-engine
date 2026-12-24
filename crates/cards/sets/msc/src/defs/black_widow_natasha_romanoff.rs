use crate::ids::BLACK_WIDOW_NATASHA_ROMANOFF;
use mtg_engine_core::card::CardDefinition;

// Black Widow, Natasha Romanoff
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_NATASHA_ROMANOFF,
        "Black Widow, Natasha Romanoff",
        "{1}{R}",
        &["Human", "Assassin", "Hero"],
        2,
        2,
    )
    .legendary()
}
