use crate::ids::SEVEN_OF_NINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Seven of Nine: Whenever you face a dilemma, draw a card. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVEN_OF_NINE,
        "Seven of Nine",
        "{2}{U}{B}",
        &["Human", "Scientist"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        // Rule 700.17.
        Ability::triggered(Trigger::faces_dilemma(Who::You), vec![], Effect::draw(1))
            .with_text("Whenever you face a dilemma, draw a card."),
    )
}
