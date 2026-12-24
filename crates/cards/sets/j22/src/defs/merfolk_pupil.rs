use crate::helpers::*;
use crate::ids::MERFOLK_PUPIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Merfolk Pupil: When this creature enters, draw a card, then discard a card.
// {1}{U}, Exile this card from your graveyard: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_PUPIL,
        "Merfolk Pupil",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{1}{U}"), Cost::ExileThis],
        loot(),
        None,
        "{1}{U}, Exile this card from your graveyard: Draw a card, then discard a card.",
    ))
}
