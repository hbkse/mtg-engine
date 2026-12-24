use crate::helpers::*;
use crate::ids::SINUOUS_BENTHISAUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sinuous Benthisaur: When this creature enters, look at the top X cards of your library, where X is the number of Caves you control plus the number of Cave cards in your graveyard. Put two of those cards into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let caves = || {
        count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().you_control().subtype("Cave"),
            ObjectFilter::card_in_graveyard().you_own().subtype("Cave"),
        ]))
    };
    CardDefinition::creature(
        SINUOUS_BENTHISAUR,
        "Sinuous Benthisaur",
        "{5}{U}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(caves()),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top X cards of your library, where X is the number of Caves you control plus the number of Cave cards in your graveyard. Put two of those cards into your hand and the rest on the bottom of your library in a random order."),
    )
}
