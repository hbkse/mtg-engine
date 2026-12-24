use crate::helpers::*;
use crate::ids::JACES_ARCHIVIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Jace's Archivist: {U}, {T}: Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACES_ARCHIVIST,
        "Jace's Archivist",
        "{1}{U}{U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                // Rule 608.2h: each player's discards this way, all of them
                // done before anyone draws.
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::GreatestForPlayers {
                        players: PlayerRef::EachPlayer,
                        amount: Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::Discarded)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }),
                    },
                },
            ]),
        )
        .with_text("{U}, {T}: Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way."),
    )
}
