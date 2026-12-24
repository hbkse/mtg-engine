use crate::ids::THE_LADY_OF_THE_MOUNTAIN;
use mtg_engine_core::card::CardDefinition;

// The Lady of the Mountain
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_LADY_OF_THE_MOUNTAIN,
        "The Lady of the Mountain",
        "{4}{R}{G}",
        &["Giant"],
        5,
        5,
    )
    .legendary()
}
