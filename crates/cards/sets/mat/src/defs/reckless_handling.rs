use crate::helpers::*;
use crate::ids::RECKLESS_HANDLING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reckless Handling: Search your library for an artifact card, reveal it, put it into your hand, shuffle, then discard a card at random. If an artifact card was discarded this way, Reckless Handling deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_HANDLING, "Reckless Handling", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Artifact),
                1,
                CardDestination::Hand,
            ),
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
            // Rule 701.9b: the discarded card as it was in the hand.
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Discarded).object(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ),
                    window: Window::ThisResolution,
                },
                damage_each_opponent(2),
            ),
        ]),
    )
}
