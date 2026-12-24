use crate::ids::REVERSE_POLARITY;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reverse Polarity: You gain X life, where X is twice the damage dealt to you so far this turn by artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERSE_POLARITY, "Reverse Polarity", "{W}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(Amount::SumEvents {
                    event: EventFilter::player_dealt_damage(Who::You, None).source(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ),
                    window: Window::ThisTurn,
                }),
                2,
            ),
        },
    )
}
