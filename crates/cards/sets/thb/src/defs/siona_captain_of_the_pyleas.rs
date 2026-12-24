use crate::helpers::*;
use crate::ids::SIONA_CAPTAIN_OF_THE_PYLEAS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Siona, Captain of the Pyleas: When Siona enters, look at the top seven cards of your library. You may reveal an Aura card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Whenever an Aura you control becomes attached to a creature you control, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIONA_CAPTAIN_OF_THE_PYLEAS,
        "Siona, Captain of the Pyleas",
        "{1}{G}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library().subtype("Aura"),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When Siona enters, look at the top seven cards of your library. You may reveal an Aura card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(creatures_you_control())
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Aura")
                            .you_control(),
                    )),
            ),
            vec![],
            Effect::create_tokens(token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever an Aura you control becomes attached to a creature you control, create a 1/1 white Human Soldier creature token."),
    )
}
