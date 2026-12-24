use crate::ids::OVERWRITE_THE_MULTIVERSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Overwrite the Multiverse: Exile all creatures. Empower Jace X, where X is the number of creatures exiled this way. (Put that many loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        OVERWRITE_THE_MULTIVERSE,
        "Overwrite the Multiverse",
        "{4}{B}{B}",
    )
    .spell(
        vec![],
        // Rule 701.71a: the creatures are exiled first (a Jace token that is
        // a creature goes with them); creating or choosing the Jace token
        // overwrites the exile's count, so X is the creatures exiled during
        // this resolution (608.2c).
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())),
            Effect::empower_jace_by(Amount::CountEvents {
                event: EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Exile),
                window: Window::ThisResolution,
            }),
        ]),
    )
}
