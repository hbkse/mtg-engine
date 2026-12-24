use crate::ids::JARADS_ORDERS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Jarad's Orders: Search your library for up to two creature cards and reveal them. Put one into your hand and the other into your graveyard. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JARADS_ORDERS, "Jarad's Orders", "{2}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Creature),
                2,
                CardDestination::Stay,
            )
            .without_shuffle()
            .named("found"),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_library().among(Objects::named("found")),
                1,
            )
            .named("chosen"),
            Effect::PutIntoGraveyard(Objects::Matching(
                ObjectFilter::card_in_library()
                    .among(Objects::named("found"))
                    .other_than(Objects::named("chosen")),
            )),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
