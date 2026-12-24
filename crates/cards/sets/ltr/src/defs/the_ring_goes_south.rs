use crate::helpers::*;
use crate::ids::THE_RING_GOES_SOUTH;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// The Ring Goes South: The Ring tempts you. Then reveal cards from the top of your library until you reveal X land cards, where X is the number of legendary creatures you control. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_RING_GOES_SOUTH, "The Ring Goes South", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ring_tempts_you(),
            // The new Ring-bearer is legendary by now.
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: Some(count(
                    creatures_you_control().supertype(Supertype::Legendary),
                )),
                choose: None,
            },
        ]),
    )
}
