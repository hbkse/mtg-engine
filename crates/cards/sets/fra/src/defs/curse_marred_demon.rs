use crate::ids::CURSE_MARRED_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Curse-Marred Demon: Flying, trample. When this creature enters, search your library for a card, put it into your hand, shuffle, then discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURSE_MARRED_DEMON,
        "Curse-Marred Demon",
        "{2}{R}{R}",
        &["Demon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("When this creature enters, search your library for a card, put it into your hand, shuffle, then discard a card at random."),
    )
}
