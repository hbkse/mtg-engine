use crate::ids::KING_CHEETAH;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::card::CardDefinition;

// King Cheetah: Flash
pub fn card() -> CardDefinition {
    CardDefinition::creature(KING_CHEETAH, "King Cheetah", "{3}{G}", &["Cat"], 3, 2)
        .with_keywords(&[Flash])
}
