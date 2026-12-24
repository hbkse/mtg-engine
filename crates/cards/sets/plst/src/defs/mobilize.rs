use crate::helpers::*;
use crate::ids::MOBILIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mobilize: Untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOBILIZE, "Mobilize", "{G}").spell(
        vec![],
        Effect::Untap(Objects::Matching(creatures_you_control())),
    )
}
