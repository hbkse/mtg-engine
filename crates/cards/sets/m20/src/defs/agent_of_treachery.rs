use crate::helpers::*;
use crate::ids::AGENT_OF_TREACHERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Agent of Treachery: When this creature enters, gain control of target permanent.
// At the beginning of your end step, if you control three or more permanents you don't own, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_TREACHERY,
        "Agent of Treachery",
        "{5}{U}{U}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature enters, gain control of target permanent."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(
                ObjectFilter::permanent().owned_by(ControllerFilter::Opponent),
                3,
            ),
            vec![],
            Effect::draw(3),
        )
        .with_text("At the beginning of your end step, if you control three or more permanents you don't own, draw three cards."),
    )
}
