use crate::ids::GARRUK_CALLER_OF_BEASTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Garruk, Caller of Beasts: +1: Reveal the top five cards of your library. Put all creature cards revealed this way into your hand and the rest on the bottom of your library in any order.
// −3: You may put a green creature card from your hand onto the battlefield.
// −7: You get an emblem with "Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_CALLER_OF_BEASTS,
        "Garruk, Caller of Beasts",
        "{4}{G}{G}",
        "Garruk",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }),
                // "All": the minimum is capped at the candidates, so every
                // creature card is taken.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(Creature),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("+1: Reveal the top five cards of your library. Put all creature cards revealed this way into your hand and the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(Creature)
                    .color(Color::Green),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("−3: You may put a green creature card from your hand onto the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell().with_type(Creature)),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::card_in_library().with_type(Creature),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Battlefield,
                        }),
                    },
                )
                .with_text("Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle.")],
            },
        )
        .with_text("−7: You get an emblem with \"Whenever you cast a creature spell, you may search your library for a creature card, put it onto the battlefield, then shuffle.\""),
    )
}
