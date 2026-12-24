use crate::ids::WHIPTAIL_WURM;
use mtg_engine_core::card::CardDefinition;

// Whiptail Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIPTAIL_WURM, "Whiptail Wurm", "{6}{G}", &["Wurm"], 8, 5)
}
