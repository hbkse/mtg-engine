use crate::ids::WOOLLY_THOCTAR;
use mtg_engine_core::card::CardDefinition;

// Woolly Thoctar:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOOLLY_THOCTAR,
        "Woolly Thoctar",
        "{R}{G}{W}",
        &["Beast"],
        5,
        4,
    )
}
