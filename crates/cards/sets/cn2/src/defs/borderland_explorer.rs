use crate::helpers::*;
use crate::ids::BORDERLAND_EXPLORER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Borderland Explorer: When this creature enters, each player may discard a card. Each player who discarded a card this way may search their library for a basic land card, reveal it, put it into their hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORDERLAND_EXPLORER,
        "Borderland Explorer",
        "{1}{G}",
        &["Elf", "Scout"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // "May discard a card": none or one, discarded together (rules
            // 101.4, 701.9b).
            Effect::DiscardAnyNumber {
                player: PlayerRef::EachPlayer,
                max: Some(Amount::Fixed(1)),
            },
            Effect::each_player_may_find(
                PlayerRef::EachPlayer,
                Some(Condition::Happened {
                    event: EventFilter::new(EventKind::Discarded)
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisResolution,
                }),
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::Hand,
                ),
            ),
        ]))
        .with_text("When this creature enters, each player may discard a card. Each player who discarded a card this way may search their library for a basic land card, reveal it, put it into their hand, then shuffle."),
    )
}
