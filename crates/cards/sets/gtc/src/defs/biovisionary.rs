use crate::helpers::*;
use crate::ids::BIOVISIONARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Biovisionary: At the beginning of the end step, if you control four or more creatures named Biovisionary, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOVISIONARY,
        "Biovisionary",
        "{1}{G}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            control_at_least(ObjectFilter::creature().named("Biovisionary"), 4),
            vec![],
            Effect::win_the_game(),
        )
        .with_text("At the beginning of the end step, if you control four or more creatures named Biovisionary, you win the game."),
    )
}
