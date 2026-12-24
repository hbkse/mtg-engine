use crate::ids::DARING_THUNDER_THIEF;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;

// Daring Thunder-Thief: Flash
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_THUNDER_THIEF,
        "Daring Thunder-Thief",
        "{3}{U}",
        &["Turtle", "Rogue"],
        4,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::enters_tapped())
}
