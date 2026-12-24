use crate::ids::IN_THE_PRESENCE_OF_AGES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// In the Presence of Ages: Reveal the top four cards of your library. You may put a creature card and/or a land card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IN_THE_PRESENCE_OF_AGES, "In the Presence of Ages", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                // "a creature card and/or a land card": at most one of each.
                together: vec![Together::EachMatchesADifferent(vec![
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                ])],
            },
        ]),
    )
}
