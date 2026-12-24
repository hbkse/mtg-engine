use crate::ids::SATYR_WAYFINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Satyr Wayfinder: When this creature enters, reveal the top four cards of your library. You may put a land card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATYR_WAYFINDER,
        "Satyr Wayfinder",
        "{1}{G}",
        &["Satyr"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rule 701.20a: the cards are revealed.
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, reveal the top four cards of your library. You may put a land card from among them into your hand. Put the rest into your graveyard."),
    )
}
