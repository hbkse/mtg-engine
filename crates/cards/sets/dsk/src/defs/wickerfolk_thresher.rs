use crate::helpers::*;
use crate::ids::WICKERFOLK_THRESHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wickerfolk Thresher: Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // Rules 608.2c / 400.7: the card looked at, if it's still in the library.
    let left = || ObjectFilter::in_zone(FilterZone::Library).among(Objects::named("remembered"));
    CardDefinition::creature(
        WICKERFOLK_THRESHER,
        "Wickerfolk Thresher",
        "{3}{G}",
        &["Scarecrow"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            delirium(),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::call("remembered", top()),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::ReturnToHand(Objects::Matching(left())),
            ]),
        )
        .with_text("Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand."),
    )
}
