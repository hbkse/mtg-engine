use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

/// A 1/2 red and white Human Rogue creature token with haste and "When this
/// creature enters the battlefield, it deals 1 damage to any target."
pub fn token() -> CardDefinition {
    creature(
        "Human Rogue",
        &[Color::Red, Color::White],
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters the battlefield, it deals 1 damage to any target."),
    )
}
