use crate::ids::THEIR_NAME_IS_DEATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Their Name Is Death: Destroy all nonartifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THEIR_NAME_IS_DEATH, "Their Name Is Death", "{3}{B}{B}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().not_type(CardType::Artifact),
        )),
    )
}
