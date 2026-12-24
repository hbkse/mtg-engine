use crate::ids::ROWDY_RESEARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::EventRole;

// Rowdy Research: This spell costs {1} less to cast for each creature that attacked this turn.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROWDY_RESEARCH, "Rowdy Research", "{6}{U}")
        // Rules 601.2f / 400.7: each creature that attacked, once however
        // many times it attacked, counted as the spell is cast.
        .with_ability(Ability::CostsLessBy(Amount::CountDistinct {
            event: EventFilter::new(EventKind::Attacked),
            window: Window::ThisTurn,
            role: EventRole::Object,
        }))
        .spell(vec![], Effect::draw(3))
}
