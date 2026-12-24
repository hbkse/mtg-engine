use crate::helpers::*;
use crate::ids::TUKTUK_RUBBLEFORT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Tuktuk Rubblefort: Defender, reach
// Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUKTUK_RUBBLEFORT,
        "Tuktuk Rubblefort",
        "{2}{R}",
        &["Wall"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
}
