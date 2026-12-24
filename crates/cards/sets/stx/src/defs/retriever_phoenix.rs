use crate::ids::RETRIEVER_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Retriever Phoenix: Flying, haste
// When this creature enters, if you cast it, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
// As long as this card is in your graveyard, if you would learn, you may instead return this card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RETRIEVER_PHOENIX,
        "Retriever Phoenix",
        "{3}{R}",
        &["Phoenix"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::learn(),
        )
        .with_text("When this creature enters, if you cast it, learn."),
    )
    // Rules 113.6b / 614.1a: works only from its owner's graveyard.
    .with_ability(Ability::as_long_as(
        Condition::this_card_in_your_graveyard(),
        StaticAbility::instead_of_learning(Effect::put_onto_battlefield(Objects::This), true),
    ))
}
