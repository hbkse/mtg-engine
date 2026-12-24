use crate::helpers::*;
use crate::ids::AFTERMATH_ANALYST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aftermath Analyst: When this creature enters, mill three cards. (Put the top three cards of your library into your graveyard.)
// {3}{G}, Sacrifice this creature: Return all land cards from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFTERMATH_ANALYST,
        "Aftermath Analyst",
        "{1}{G}",
        &["Elf", "Detective"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                ),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{3}{G}, Sacrifice this creature: Return all land cards from your graveyard to the battlefield tapped."),
    )
}
