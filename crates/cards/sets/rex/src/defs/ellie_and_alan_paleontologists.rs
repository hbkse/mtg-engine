use crate::helpers::*;
use crate::ids::ELLIE_AND_ALAN_PALEONTOLOGISTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Ellie and Alan, Paleontologists: {T}, Exile a creature card from your graveyard: Discover X, where X is the mana value of the exiled card. Activate only as a sorcery. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELLIE_AND_ALAN_PALEONTOLOGISTS,
        "Ellie and Alan, Paleontologists",
        "{2}{G}{W}{U}",
        &["Human", "Scientist"],
        2,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::exile_cards(creature_card_in_your_graveyard(), 1),
            ],
            vec![],
            Effect::discover(
                PlayerRef::Controller,
                Amount::Quantity {
                    of: Objects::ExiledForCost,
                    what: Quantity::ManaValue,
                },
            ),
        )
        .activate_only_as_sorcery()
        .with_text("{T}, Exile a creature card from your graveyard: Discover X, where X is the mana value of the exiled card. Activate only as a sorcery."),
    )
}
