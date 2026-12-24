use crate::ids::ALPINE_WATCHDOG;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Alpine Watchdog: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALPINE_WATCHDOG, "Alpine Watchdog", "{1}{W}", &["Dog"], 2, 2)
        .with_keywords(&[Vigilance])
}
