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

/// A 5/1 red Elemental creature token named Lightning Rager with trample,
/// haste and "At the beginning of the end step, sacrifice this token."
pub fn token() -> CardDefinition {
    creature("Lightning Rager", &[Color::Red], &["Elemental"], 5, 1)
        .with_keywords(&[Trample, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, sacrifice this creature."),
        )
}
