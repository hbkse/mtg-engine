use crate::helpers::*;
use crate::ids::LLUWEN_IMPERFECT_NATURALIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Lluwen, Imperfect Naturalist: When Lluwen enters, mill four cards, then you may put a creature or land card from among the milled cards on top of your library.
// {2}{B/G}{B/G}{B/G}, {T}, Discard a land card: Create a 1/1 black and green Worm creature token for each land card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLUWEN_IMPERFECT_NATURALIST,
        "Lluwen, Imperfect Naturalist",
        "{B/G}{B/G}",
        &["Elf", "Druid"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }.named("milled"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When Lluwen enters, mill four cards, then you may put a creature or land card from among the milled cards on top of your library."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B/G}{B/G}{B/G}"),
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Land)),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ecl", token_ids::WORM_1_1_BLACK_GREEN)),
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                ),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{2}{B/G}{B/G}{B/G}, {T}, Discard a land card: Create a 1/1 black and green Worm creature token for each land card in your graveyard."),
    )
}
