use crate::ids::TRUTH_OR_TALE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Truth or Tale: Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put a card from the chosen pile into your hand, then put all other cards revealed this way on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUTH_OR_TALE, "Truth or Tale", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 700.3: the cards stay on top; the chosen pile is "last chosen".
            Effect::separate_piles(
                CardSource::TopOfLibrary(5),
                PlayerRef::EachOpponent,
                CardDestination::Stay,
                CardDestination::Stay,
            )
            .named("pile"),
            // One card of the chosen pile to your hand; all the other revealed
            // cards (both piles) go to the bottom in any order.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().among(Objects::named("pile")),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        ]),
    )
}
