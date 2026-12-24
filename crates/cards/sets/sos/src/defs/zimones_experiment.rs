use crate::ids::ZIMONES_EXPERIMENT;
use mtg_engine_core::card::{CardDefinition, CardType, CardType::*};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Zimone's Experiment: Look at the top five cards of your library. You may reveal up to two creature and/or land cards from among them, then put the rest on the bottom of your library in a random order. Put all land cards revealed this way onto the battlefield tapped and put all creature cards revealed this way into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZIMONES_EXPERIMENT, "Zimone's Experiment", "{3}{G}").spell(vec![], {
        let revealed = |t: CardType| {
            Objects::Matching(
                ObjectFilter::card_in_library()
                    .with_type(t)
                    .among(Objects::named("taken")),
            )
        };
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().any_type(&[Creature, Land]),
                min: 0,
                max: 2,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // Rule 701.20a.
            Effect::Reveal(Objects::named("taken")),
            Effect::PutOntoBattlefield {
                what: revealed(Land),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            Effect::ReturnToHand(revealed(Creature)),
        ])
    })
}
