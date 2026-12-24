use crate::helpers::*;
use crate::ids::MAJESTIC_GENESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Majestic Genesis: Reveal the top X cards of your library, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. You may put any number of permanent cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
            ControllerFilter::You,
        )),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::sorcery(MAJESTIC_GENESIS, "Majestic Genesis", "{6}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call_amount("x", x()),
            Effect::reveal_top(Amount::named("x")),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::named("x")),
                filter: permanent_card(FilterZone::Library),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]),
    )
}
