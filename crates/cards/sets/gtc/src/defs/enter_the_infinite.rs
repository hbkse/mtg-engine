use crate::helpers::*;
use crate::ids::ENTER_THE_INFINITE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Enter the Infinite: Draw cards equal to the number of cards in your library, then put a card from your hand on top of your library. You have no maximum hand size until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTER_THE_INFINITE, "Enter the Infinite", "{8}{U}{U}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::card_in_library().you_own()),
            },
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand().you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Top,
            },
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::NoMaximumHandSize,
            ))),
        ]),
    )
}
