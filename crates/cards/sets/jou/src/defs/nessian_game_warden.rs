use crate::helpers::*;
use crate::ids::NESSIAN_GAME_WARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Nessian Game Warden: When this creature enters, look at the top X cards of your library, where X is the number of Forests you control. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NESSIAN_GAME_WARDEN,
        "Nessian Game Warden",
        "{3}{G}{G}",
        &["Beast"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(count(
                ObjectFilter::permanent().you_control().subtype("Forest"),
            )),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top X cards of your library, where X is the number of Forests you control. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
}
