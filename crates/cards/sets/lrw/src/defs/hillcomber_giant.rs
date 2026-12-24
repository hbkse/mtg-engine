use crate::ids::HILLCOMBER_GIANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hillcomber Giant: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HILLCOMBER_GIANT,
        "Hillcomber Giant",
        "{2}{W}{W}",
        &["Giant", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
