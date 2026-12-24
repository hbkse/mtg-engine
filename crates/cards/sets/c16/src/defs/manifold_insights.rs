use crate::helpers::*;
use crate::ids::MANIFOLD_INSIGHTS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Manifold Insights: Reveal the top ten cards of your library. Starting with the next opponent in turn order, each opponent chooses a different nonland card from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let revealed = || ObjectFilter::card_in_library().among(Objects::named("revealed"));
    CardDefinition::sorcery(MANIFOLD_INSIGHTS, "Manifold Insights", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(10)).named("revealed"),
            Effect::choose_objects(
                PlayerRef::EachOpponent,
                revealed().not_type(CardType::Land),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::PutIntoLibrary {
                what: Objects::Matching(revealed()),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
