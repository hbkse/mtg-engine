use crate::helpers::*;
use crate::ids::GOBLIN_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Goblin Champion: Haste
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CHAMPION,
        "Goblin Champion",
        "{R}",
        &["Goblin", "Warrior"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::exalted())
}
