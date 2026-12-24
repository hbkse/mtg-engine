use crate::ids::THOSE_WHO_SERVE;
use mtg_engine_core::card::CardDefinition;

// Those Who Serve:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOSE_WHO_SERVE,
        "Those Who Serve",
        "{2}{W}",
        &["Zombie"],
        2,
        4,
    )
}
