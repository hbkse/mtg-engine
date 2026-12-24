use crate::helpers::*;
use crate::ids::MANIC_SCRIBE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Manic Scribe: When this creature enters, each opponent mills three cards.
// Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, that player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANIC_SCRIBE,
        "Manic Scribe",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, each opponent mills three cards."),
    )
    .with_ability(
        // Rule 603.4.
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            delirium(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, that player mills three cards."),
    )
}
