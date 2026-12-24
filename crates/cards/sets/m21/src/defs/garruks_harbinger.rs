use crate::ids::GARRUKS_HARBINGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Garruk's Harbinger: Hexproof from black
// Whenever this creature deals combat damage to a player or planeswalker, look at that many cards from the top of your library. You may reveal a creature card or Garruk planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // "Deals combat damage to a player or planeswalker": to a player, or to
    // a permanent that's a planeswalker.
    let to_player_or_planeswalker = Trigger::AnyOf(vec![
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        ),
        Trigger::On(
            EventFilter::new(EventKind::DamageDealt)
                .source(ObjectFilter::attached_self())
                .with(EventPredicate::Combat(true))
                .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
        ),
    ]);
    CardDefinition::creature(
        GARRUKS_HARBINGER,
        "Garruk's Harbinger",
        "{1}{G}{G}",
        &["Beast"],
        4,
        3,
    )
    // Rule 702.11d.
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::triggered(
            to_player_or_planeswalker,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Planeswalker)
                        .subtype("Garruk"),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Whenever this creature deals combat damage to a player or planeswalker, look at that many cards from the top of your library. You may reveal a creature card or Garruk planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
