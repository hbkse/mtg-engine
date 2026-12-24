use crate::ids::GROUNDSWELL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Groundswell: Target creature gets +2/+2 until end of turn.
// Landfall — If you had a land enter the battlefield under your control this turn, that creature gets +4/+4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GROUNDSWELL, "Groundswell", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Happened {
                event: EventFilter::new(EventKind::Entered).object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                window: Window::ThisTurn,
            },
            Effect::pump(0, 4, 4),
            Effect::pump(0, 2, 2),
        ),
    )
}
