use crate::ids::FORK_IN_THE_ROAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fork in the Road: Search your library for up to two basic land cards and reveal them. Put one into your hand and the other into your graveyard. Then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(FORK_IN_THE_ROAD, "Fork in the Road", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.23: the found cards stay in the library until placed.
            Effect::Search {
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(2),
                together: vec![],
                destination: CardDestination::Stay,
                shuffle: false,
            }
            .named("found"),
            Effect::Reveal(Objects::Matching(found())),
            Effect::choose_objects(PlayerRef::Controller, found(), 1).named("chosen"),
            Effect::PutIntoGraveyard(Objects::Matching(
                found().other_than(Objects::named("chosen")),
            )),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
