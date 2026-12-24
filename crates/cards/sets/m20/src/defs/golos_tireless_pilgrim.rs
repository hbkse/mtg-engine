use crate::helpers::*;
use crate::ids::GOLOS_TIRELESS_PILGRIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Golos, Tireless Pilgrim: When Golos enters, you may search your library for a land card, put that card onto the battlefield tapped, then shuffle.
// {2}{W}{U}{B}{R}{G}: Exile the top three cards of your library. You may play them this turn without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLOS_TIRELESS_PILGRIM,
        "Golos, Tireless Pilgrim",
        "{5}",
        &["Scout"],
        3,
        5,
    )
    .also_type(Artifact)
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(Land), 1, CardDestination::BattlefieldTapped)),
        })
        .with_text("When Golos enters, you may search your library for a land card, put that card onto the battlefield tapped, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{2}{W}{U}{B}{R}{G}: Exile the top three cards of your library. You may play them this turn without paying their mana costs."),
    )
}
