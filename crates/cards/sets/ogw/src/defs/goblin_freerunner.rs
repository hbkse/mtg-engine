use crate::ids::GOBLIN_FREERUNNER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Goblin Freerunner: Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FREERUNNER,
        "Goblin Freerunner",
        "{3}{R}",
        &["Goblin", "Warrior", "Ally"],
        3,
        2,
    )
    .with_ability(Ability::surge("{1}{R}"))
    .with_keywords(&[Keyword::Menace])
}
