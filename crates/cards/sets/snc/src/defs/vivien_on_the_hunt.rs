use crate::helpers::*;
use crate::ids::VIVIEN_ON_THE_HUNT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Vivien on the Hunt: +2: You may sacrifice a creature. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put it onto the battlefield, then shuffle.
// +1: Mill five cards, then put any number of creature cards milled this way into your hand.
// −1: Create a 4/4 green Rhino Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VIVIEN_ON_THE_HUNT,
        "Vivien on the Hunt",
        "{4}{G}{G}",
        "Vivien",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control(),
                },
                // Rule 608.2h: the sacrificed creature's mana value as it
                // last existed.
                then: Some(Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .mana_value_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::named("paid"),
                                what: Quantity::ManaValue,
                            }),
                            1,
                        )),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                })),
                otherwise: None,
            },
        )
        .with_text("+2: You may sacrifice a creature. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(5),
                }.named("milled"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("milled"))
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("+1: Mill five cards, then put any number of creature cards milled this way into your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::create_tokens(token("snc", token_ids::RHINO_WARRIOR), 1),
        )
        .with_text("−1: Create a 4/4 green Rhino Warrior creature token."),
    )
}
