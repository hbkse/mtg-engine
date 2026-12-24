use crate::ids::AVEN_SQUIRE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Aven Squire: Flying
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SQUIRE,
        "Aven Squire",
        "{1}{W}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::exalted())
}
