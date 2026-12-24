use crate::helpers::*;
use crate::ids::EYE_OF_YAWGMOTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Eye of Yawgmoth: {3}, {T}, Sacrifice a creature: Reveal a number of cards from the top of your library equal to the sacrificed creature's power. Put one into your hand and exile the rest.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its power as it last existed.
    let power = || Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::TotalPowerAsLastExisted,
    };
    CardDefinition::artifact(EYE_OF_YAWGMOTH, "Eye of Yawgmoth", "{3}").with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(power()),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(power()),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Exile,
                    together: vec![],
                },
            ]),
        )
        .with_text("{3}, {T}, Sacrifice a creature: Reveal a number of cards from the top of your library equal to the sacrificed creature's power. Put one into your hand and exile the rest."),
    )
}
