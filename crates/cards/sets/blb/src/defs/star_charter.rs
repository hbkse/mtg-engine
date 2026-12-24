use crate::helpers::*;
use crate::ids::STAR_CHARTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Star Charter: Flying
// At the beginning of your end step, if you gained or lost life this turn, look at the top four cards of your library. You may reveal a creature card with power 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAR_CHARTER,
        "Star Charter",
        "{3}{W}",
        &["Bat", "Cleric"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Any(vec![
                gained_life_this_turn(),
                Condition::happened_this_turn(EventFilter::life_lost(Who::You)),
            ]),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_power(3),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("At the beginning of your end step, if you gained or lost life this turn, look at the top four cards of your library. You may reveal a creature card with power 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
