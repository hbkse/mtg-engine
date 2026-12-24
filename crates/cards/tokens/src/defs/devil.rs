use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

/// A 1/1 red Devil creature token with "When this creature dies, it deals
/// 1 damage to any target."
pub fn token() -> CardDefinition {
    creature("Devil", &[Color::Red], &["Devil"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to any target."),
    )
}
