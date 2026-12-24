use crate::helpers::*;
use crate::ids::SERENE_SLEUTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Serene Sleuth: When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// At the beginning of combat on your turn, investigate for each goaded creature you control. Then each creature you control is no longer goaded.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERENE_SLEUTH,
        "Serene Sleuth",
        "{1}{W}",
        &["Human", "Detective"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::investigate_by(
                    PlayerRef::Controller,
                    count(creatures_you_control().goaded(true)),
                ),
                Effect::NoLongerGoaded(Objects::Matching(creatures_you_control())),
            ]),
        )
        .with_text("At the beginning of combat on your turn, investigate for each goaded creature you control. Then each creature you control is no longer goaded."),
    )
}
