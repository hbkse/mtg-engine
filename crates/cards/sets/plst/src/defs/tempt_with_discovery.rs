use crate::ids::TEMPT_WITH_DISCOVERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Tempt with Discovery: Tempting offer — Search your library for a land card and put it onto the battlefield. Each opponent may search their library for a land card and put it onto the battlefield. For each opponent who searches a library this way, search your library for a land card and put it onto the battlefield. Then each player who searched a library this way shuffles.
pub fn card() -> CardDefinition {
    // "Who searches a library this way" (rule 701.23a: finding nothing is
    // still searching).
    let searched = || Condition::Happened {
        event: EventFilter::new(EventKind::Searched)
            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
        window: Window::ThisResolution,
    };
    // Rule 701.24a: one shuffle, at the end, for each player who searched.
    let shuffles = Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::when(
            searched(),
            Effect::Shuffle {
                player: PlayerRef::ThatPlayer,
            },
        )),
    };
    let search = || {
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Land),
            1,
            CardDestination::Battlefield,
        )
        .without_shuffle()
    };
    CardDefinition::sorcery(TEMPT_WITH_DISCOVERY, "Tempt with Discovery", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            search(),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(search()),
                }),
            },
            Effect::Repeat {
                times: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(searched()),
                },
                effect: Box::new(search()),
            },
            shuffles,
        ]),
    )
}
