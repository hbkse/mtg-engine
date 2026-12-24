use crate::ids::CLIFFTOP_LOOKOUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Clifftop Lookout: Reach
// When this creature enters, reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIFFTOP_LOOKOUT,
        "Clifftop Lookout",
        "{2}{G}",
        &["Frog", "Scout"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("When this creature enters, reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order."),
    )
}
