use crate::helpers::*;
use crate::ids::SPINNER_OF_SOULS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Spinner of Souls: Reach. Whenever another nontoken creature you control dies, you may reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINNER_OF_SOULS,
        "Spinner of Souls",
        "{2}{G}",
        &["Spider", "Spirit"],
        4,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control().token(false).other()),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(Creature),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            }),
        },
    ).with_text("Whenever another nontoken creature you control dies, you may reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order."))
}
