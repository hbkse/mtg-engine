use crate::helpers::*;
use crate::ids::MINDWRACK_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Mindwrack Demon: Flying, trample
// When this creature enters, mill four cards.
// Delirium — At the beginning of your upkeep, you lose 4 life unless there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDWRACK_DEMON,
        "Mindwrack Demon",
        "{2}{B}{B}",
        &["Demon"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When this creature enters, mill four cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(Condition::Not(Box::new(delirium())), lose(4, PlayerRef::Controller)),
        )
        .with_text("Delirium — At the beginning of your upkeep, you lose 4 life unless there are four or more card types among cards in your graveyard."),
    )
}
