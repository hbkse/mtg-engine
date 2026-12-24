use crate::ids::HAPPY_HOGAN_DAUNTLESS_DRIVER;
use mtg_engine_core::card::CardDefinition;

// Happy Hogan, Dauntless Driver
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAPPY_HOGAN_DAUNTLESS_DRIVER,
        "Happy Hogan, Dauntless Driver",
        "{R}",
        &["Human", "Pilot"],
        2,
        1,
    )
    .legendary()
}
