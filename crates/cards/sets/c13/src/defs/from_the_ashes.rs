use crate::ids::FROM_THE_ASHES;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// From the Ashes: Destroy all nonbasic lands. For each land destroyed this way, its controller may search their library for a basic land card and put it onto the battlefield. Then each player who searched their library this way shuffles.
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
    CardDefinition::sorcery(FROM_THE_ASHES, "From the Ashes", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )),
            // Rule 101.4: each player in turn, one choice for each land of
            // theirs that was destroyed, wherever it went.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::Repeat {
                    times: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Destroyed)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(
                            Effect::search_library(
                                ObjectFilter::basic_land_card_in_library(),
                                1,
                                CardDestination::Battlefield,
                            )
                            .without_shuffle(),
                        ),
                    }),
                }),
            },
            shuffles,
        ]),
    )
}
