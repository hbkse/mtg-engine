use crate::helpers::*;
use crate::ids::PATH_OF_THE_ANIMIST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Path of the Animist: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
// Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_THE_ANIMIST, "Path of the Animist", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                2,
                CardDestination::BattlefieldTapped,
            ),
            will_of_the_planeswalkers(),
        ]),
    )
}
