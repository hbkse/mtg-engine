use crate::helpers::*;
use crate::ids::TEAPOT_SLINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Teapot Slinger: Menace
// Whenever you expend 4, this creature deals 2 damage to each opponent. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEAPOT_SLINGER,
        "Teapot Slinger",
        "{3}{R}",
        &["Raccoon", "Warrior"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("Whenever you expend 4, this creature deals 2 damage to each opponent."),
    )
}
