use crate::ids::MYSTERIES_OF_THE_DEEP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Mysteries of the Deep: Draw two cards.
// Landfall — If you had a land enter the battlefield under your control this turn, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTERIES_OF_THE_DEEP, "Mysteries of the Deep", "{4}{U}").spell(
        vec![],
        Effect::if_else(
            Condition::Happened {
                event: EventFilter::new(EventKind::Entered).object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                window: Window::ThisTurn,
            },
            Effect::draw(3),
            Effect::draw(2),
        ),
    )
}
