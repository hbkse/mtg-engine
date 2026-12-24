use crate::ids::MERFOLK_OF_THE_DEPTHS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Merfolk of the Depths: Flash (You may cast this spell any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_OF_THE_DEPTHS,
        "Merfolk of the Depths",
        "{4}{G/U}{G/U}",
        &["Merfolk", "Soldier"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flash])
}
