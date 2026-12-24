use crate::ids::MAGNIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Magnify: All creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGNIFY, "Magnify", "{G}").spell(
        vec![],
        Effect::pump(Objects::Matching(ObjectFilter::creature()), 1, 1),
    )
}
