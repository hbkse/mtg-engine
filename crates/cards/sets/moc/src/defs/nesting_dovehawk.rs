use crate::helpers::*;
use crate::ids::NESTING_DOVEHAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Nesting Dovehawk: Flying
// At the beginning of combat on your turn, populate. (Create a token that's a copy of a creature token you control.)
// Whenever a creature token you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NESTING_DOVEHAWK,
        "Nesting Dovehawk",
        "{3}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::populate(),
        )
        .with_text("At the beginning of combat on your turn, populate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(true)),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever a creature token you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
