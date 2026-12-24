use crate::ids::RALLY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rally: Blocking creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY, "Rally", "{W}{W}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().is_blocking()),
            1,
            1,
        ),
    )
}
