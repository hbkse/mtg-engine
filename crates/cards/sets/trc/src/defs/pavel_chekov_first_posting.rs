use crate::ids::PAVEL_CHEKOV_FIRST_POSTING;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Pavel Chekov, First Posting: If you would draw a card, you may instead choose land or nonland and reveal cards from the top of your library until you reveal a card of the chosen kind. Put that card into your hand and put all other cards revealed this way on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let reveal_until = |filter: ObjectFilter| Effect::RevealUntil {
        player: PlayerRef::Controller,
        filter,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryRandomOrder,
        count: None,
        choose: None,
    };
    let lands = ObjectFilter::card_in_library().with_type(CardType::Land);
    let nonlands = ObjectFilter::card_in_library().not_type(CardType::Land);
    CardDefinition::creature(
        PAVEL_CHEKOV_FIRST_POSTING,
        "Pavel Chekov, First Posting",
        "{2}{G}{U}",
        &["Human", "Pilot"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Optional(Box::new(Instead::Effect(Box::new(Effect::ChoiceOf(vec![
            reveal_until(lands).worded("Land"),
            reveal_until(nonlands).worded("Nonland"),
        ]))))),
    }))
}
