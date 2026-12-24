use crate::ids::UNDERSEA_INVADER;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;

// Undersea Invader: Flash (You may cast this spell any time you could cast an instant.)
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERSEA_INVADER,
        "Undersea Invader",
        "{4}{U}{U}",
        &["Giant", "Rogue"],
        5,
        6,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::enters_tapped())
}
