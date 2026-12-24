use crate::ids::FINAL_PARTING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Final Parting: Search your library for two cards. Put one into your hand and the other into your graveyard. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_PARTING, "Final Parting", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.23: the two found cards stay in the library until chosen.
            Effect::Search {
                filter: ObjectFilter::card_in_library(),
                max: Amount::Fixed(2),
                together: vec![],
                destination: CardDestination::Stay,
                shuffle: false,
            }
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
