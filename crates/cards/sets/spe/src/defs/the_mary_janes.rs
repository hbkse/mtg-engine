use crate::helpers::*;
use crate::ids::THE_MARY_JANES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::EventRole;

// The Mary Janes: This spell costs {1} less to cast for each creature that attacked this turn.
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MARY_JANES,
        "The Mary Janes",
        "{3}{R}",
        &["Human", "Bard", "Performer"],
        3,
        3,
    )
    .legendary()
    // Rules 601.2f / 400.7: each creature that attacked, once however
    // many times it attacked, counted as the spell is cast.
    .with_ability(Ability::CostsLessBy(Amount::CountDistinct {
        event: EventFilter::new(EventKind::Attacked),
        window: Window::ThisTurn,
        role: EventRole::Object,
    }))
    .with_keywords(&[Keyword::Menace])
}
