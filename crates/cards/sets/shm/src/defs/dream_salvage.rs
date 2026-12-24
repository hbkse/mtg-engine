use crate::ids::DREAM_SALVAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::*;

// Dream Salvage: Draw cards equal to the number of cards target opponent discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREAM_SALVAGE, "Dream Salvage", "{U/B}").spell(
        vec![TargetSpec::opponent()],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::CountEvents {
                event: EventFilter::new(EventKind::Discarded)
                    .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                window: Window::ThisTurn,
            },
        },
    )
}
