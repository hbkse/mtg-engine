use crate::ids::STENCH_OF_DECAY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stench of Decay: Nonartifact creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STENCH_OF_DECAY, "Stench of Decay", "{1}{B}{B}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().not_type(CardType::Artifact)),
            -1,
            -1,
        ),
    )
}
