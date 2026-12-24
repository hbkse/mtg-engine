use crate::ids::HELL_SWARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hell Swarm: All creatures get -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HELL_SWARM, "Hell Swarm", "{B}").spell(
        vec![],
        Effect::pump(Objects::Matching(ObjectFilter::creature()), -1, 0),
    )
}
