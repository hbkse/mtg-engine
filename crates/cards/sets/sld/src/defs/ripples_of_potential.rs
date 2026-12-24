use crate::ids::RIPPLES_OF_POTENTIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Ripples of Potential: Proliferate, then choose any number of permanents you control that had a counter put on them this way. Those permanents phase out. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there. Treat phased-out permanents and anything attached to them as though they don't exist until their controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIPPLES_OF_POTENTIAL, "Ripples of Potential", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Proliferate,
            // Rule 608.2c: the counters put since this spell began to
            // resolve are the ones this proliferating put.
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent().you_control().events_during(
                    EventFilter::new(EventKind::CountersPut),
                    EventRole::Object,
                    Window::ThisResolution,
                ),
            )
            .named("chosen"),
            Effect::phase_out(Objects::named("chosen")),
        ]),
    )
}
