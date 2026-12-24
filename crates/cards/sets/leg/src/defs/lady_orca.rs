use crate::ids::LADY_ORCA;
use mtg_engine_core::card::CardDefinition;

// Lady Orca
pub fn card() -> CardDefinition {
    CardDefinition::creature(LADY_ORCA, "Lady Orca", "{5}{B}{R}", &["Demon"], 7, 4).legendary()
}
