use crate::ids::SPHINX_OF_THE_SECOND_SUN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::turn::Step;

// Sphinx of the Second Sun: Flying
// At the beginning of each of your postcombat main phases, there is an additional beginning phase after this phase. (The beginning phase includes the untap, upkeep, and draw steps.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_SECOND_SUN,
        "Sphinx of the Second Sun",
        "{6}{U}{U}",
        &["Sphinx"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![],
            // Rule 500.8: a phase that begins with its untap step is the
            // whole beginning phase.
            Effect::AdditionalStepsAfterPhase {
                step: Step::Untap,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each of your postcombat main phases, there is an additional beginning phase after this phase."),
    )
}
