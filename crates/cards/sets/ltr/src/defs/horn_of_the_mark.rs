use crate::helpers::*;
use crate::ids::HORN_OF_THE_MARK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Horn of the Mark: Whenever two or more creatures you control attack a player, look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORN_OF_THE_MARK, "Horn of the Mark", "{2}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(
                    Who::You,
                    creatures_you_control().attacking_player(ControllerFilter::Any),
                    2,
                ),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever two or more creatures you control attack a player, look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
