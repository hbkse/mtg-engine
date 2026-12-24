use crate::ids::WILT_LEAF_CAVALIERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wilt-Leaf Cavaliers: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILT_LEAF_CAVALIERS,
        "Wilt-Leaf Cavaliers",
        "{G/W}{G/W}{G/W}",
        &["Elf", "Knight"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
}
