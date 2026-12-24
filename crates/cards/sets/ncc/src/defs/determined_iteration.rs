use crate::helpers::*;
use crate::ids::DETERMINED_ITERATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Determined Iteration: At the beginning of combat on your turn, populate. The token created this way gains haste. Sacrifice it at the beginning of the next end step. (To populate, create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DETERMINED_ITERATION, "Determined Iteration", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::populate().named("created"),
                    // Rule 611.2a: no duration stated.
                    gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("At the beginning of combat on your turn, populate. The token created this way gains haste. Sacrifice it at the beginning of the next end step."),
        )
}
