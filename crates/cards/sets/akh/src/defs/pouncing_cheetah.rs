use crate::ids::POUNCING_CHEETAH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Pouncing Cheetah: Flash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POUNCING_CHEETAH,
        "Pouncing Cheetah",
        "{2}{G}",
        &["Cat"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
}
