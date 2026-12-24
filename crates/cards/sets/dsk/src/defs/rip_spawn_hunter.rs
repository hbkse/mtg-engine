use crate::helpers::*;
use crate::ids::RIP_SPAWN_HUNTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Rip, Spawn Hunter: Survival — At the beginning of your second main phase, if Rip is tapped, reveal the top X cards of your library, where X is its power. Put any number of creature and/or Vehicle cards with different powers from among them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is its power as the ability resolves (or as it last
    // existed).
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        RIP_SPAWN_HUNTER,
        "Rip, Spawn Hunter",
        "{2}{G}{W}",
        &["Human", "Survivor"],
        4,
        4,
    )
    .legendary()
    .with_ability(survival(
        vec![],
        Effect::seq(vec![
            // Rule 701.20a: the cards are revealed.
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(x()),
            }),
            // Rules 608.2d / 208.1: any number, no two with the same power.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(x()),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    ObjectFilter::in_zone(FilterZone::Any).subtype("Vehicle"),
                ]),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![Together::DifferentPowers],
            },
        ]),
        "Survival — At the beginning of your second main phase, if Rip is tapped, reveal the top X cards of your library, where X is its power. Put any number of creature and/or Vehicle cards with different powers from among them into your hand. Put the rest on the bottom of your library in a random order.",
    ))
}
