use crate::ids::GOBLIN_WAR_BUGGY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Goblin War Buggy: Haste
// Echo {1}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_WAR_BUGGY,
        "Goblin War Buggy",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo("{1}{R}"))
}
