use crate::ids::ABUNDANT_HARVEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Abundant Harvest: Choose land or nonland. Reveal cards from the top of your library until you reveal a card of the chosen kind. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let reveal_until = |filter: ObjectFilter| Effect::RevealUntil {
        player: PlayerRef::Controller,
        filter,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryRandomOrder,
        count: None,
        choose: None,
    };
    CardDefinition::sorcery(ABUNDANT_HARVEST, "Abundant Harvest", "{G}").spell(
        vec![],
        Effect::ChoiceOf(vec![
            reveal_until(ObjectFilter::card_in_library().with_type(CardType::Land)).worded("Land"),
            reveal_until(ObjectFilter::card_in_library().not_type(CardType::Land))
                .worded("Nonland"),
        ]),
    )
}
