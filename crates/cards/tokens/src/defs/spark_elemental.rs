use crate::tokens::creature;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::turn::Step;

/// A 3/1 red Elemental creature token named Spark Elemental with trample,
/// haste and "At the beginning of the end step, sacrifice this token."
pub fn token() -> CardDefinition {
    creature("Spark Elemental", &[Color::Red], &["Elemental"], 3, 1)
        .with_keywords(&[Haste, Trample])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, sacrifice Spark Elemental."),
        )
}
