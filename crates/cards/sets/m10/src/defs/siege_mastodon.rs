use crate::ids::SIEGE_MASTODON;
use mtg_engine_core::card::CardDefinition;

// Siege Mastodon: vanilla 3/5.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_MASTODON,
        "Siege Mastodon",
        "{4}{W}",
        &["Elephant"],
        3,
        5,
    )
}
