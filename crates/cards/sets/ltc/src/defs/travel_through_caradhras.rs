use crate::helpers::*;
use crate::ids::TRAVEL_THROUGH_CARADHRAS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Travel Through Caradhras: Council's dilemma — Starting with you, each player votes for Redhorn Pass or Mines of Moria. For each Redhorn Pass vote, search your library for a basic land card and put it onto the battlefield tapped. If you search your library this way, shuffle. For each Mines of Moria vote, return a card from your graveyard to your hand.
// Exile Travel Through Caradhras.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        TRAVEL_THROUGH_CARADHRAS,
        "Travel Through Caradhras",
        "{5}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["Redhorn Pass", "Mines of Moria"]),
            // You search, whoever's vote it is.
            Effect::for_each_vote(
                0,
                Effect::ForEachPlayer {
                    players: PlayerRef::Controller,
                    effect: Box::new(Effect::Search {
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                        shuffle: false,
                    }),
                },
            ),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Searched).by(Who::You),
                    window: Window::ThisResolution,
                },
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ),
            Effect::for_each_vote(
                1,
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_graveyard().you_own(),
                        1,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
