use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Lifelink};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

/// Reliquary Dragon: a 4/4 Dragon token that is all colors, with flying,
/// lifelink and "When this token enters, it deals 3 damage to any target."
pub fn token() -> CardDefinition {
    creature(
        "Reliquary Dragon",
        &[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ],
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this token enters, it deals 3 damage to any target."),
    )
}
