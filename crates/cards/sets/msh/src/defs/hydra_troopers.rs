use crate::helpers::*;
use crate::ids::HYDRA_TROOPERS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// HYDRA Troopers: When this creature enters, create a tapped 2/1 black Villain creature token with menace if there are two or more creature cards in your graveyard. Otherwise, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRA_TROOPERS,
        "HYDRA Troopers",
        "{2}{B}",
        &["Human", "Soldier", "Villain"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::if_else(
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 2,
            },
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("msh", token_ids::VILLAIN)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        ))
        .with_text("When this creature enters, create a tapped 2/1 black Villain creature token with menace if there are two or more creature cards in your graveyard. Otherwise, mill two cards."),
    )
}
