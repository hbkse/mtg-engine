use crate::helpers::*;
use crate::ids::NAVIGATION_ORB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Navigation Orb: {2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards and/or Gate cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::artifact(NAVIGATION_ORB, "Navigation Orb", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic),
                        ObjectFilter::card_in_library().subtype("Gate"),
                    ]),
                    2,
                    CardDestination::Stay,
                )
                .without_shuffle()
                .named("found"),
                Effect::Reveal(Objects::named("found")),
                Effect::choose_objects(PlayerRef::Controller, found.clone(), 1).named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::ReturnToHand(Objects::Matching(
                    found.other_than(Objects::named("chosen")),
                )),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards and/or Gate cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle."),
    )
}
