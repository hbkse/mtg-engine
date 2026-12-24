use crate::helpers::*;
use crate::ids::COVETOUS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Covetous Dragon: Flying
// When you control no artifacts, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COVETOUS_DRAGON,
        "Covetous Dragon",
        "{4}{R}",
        &["Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 603.8: a state trigger.
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(one_exists(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no artifacts, sacrifice this creature."),
    )
}
