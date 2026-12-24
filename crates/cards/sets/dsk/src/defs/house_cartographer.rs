use crate::helpers::*;
use crate::ids::HOUSE_CARTOGRAPHER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// House Cartographer: Survival — At the beginning of your second main phase, if this creature is tapped, reveal cards from the top of your library until you reveal a land card. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOUSE_CARTOGRAPHER,
        "House Cartographer",
        "{1}{G}",
        &["Human", "Scout", "Survivor"],
        2,
        2,
    )
    .with_ability(survival(
        vec![],
        Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            count: None,
            choose: None,
        },
        "Survival — At the beginning of your second main phase, if this creature is tapped, reveal cards from the top of your library until you reveal a land card. Put that card into your hand and the rest on the bottom of your library in a random order.",
    ))
}
