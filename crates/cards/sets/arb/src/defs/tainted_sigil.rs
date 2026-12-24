use crate::ids::TAINTED_SIGIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};

// Tainted Sigil: {T}, Sacrifice this artifact: You gain life equal to the total life lost by all players this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAINTED_SIGIL, "Tainted Sigil", "{1}{W}{B}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::SumEvents {
                    event: EventFilter::new(EventKind::LifeLost),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("{T}, Sacrifice this artifact: You gain life equal to the total life lost by all players this turn. (Damage causes loss of life.)"),
    )
}
