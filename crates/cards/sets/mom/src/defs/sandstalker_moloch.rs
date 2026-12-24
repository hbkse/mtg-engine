use crate::ids::SANDSTALKER_MOLOCH;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sandstalker Moloch: Flash
// When this creature enters, if an opponent cast a blue and/or black spell this turn, look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTALKER_MOLOCH,
        "Sandstalker Moloch",
        "{1}{G}{G}",
        &["Lizard"],
        4,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::happened_this_turn(EventFilter::cast(
                Who::Opponent,
                ObjectFilter::spell().color(Color::Blue).color(Color::Black),
            )),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When this creature enters, if an opponent cast a blue and/or black spell this turn, look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
