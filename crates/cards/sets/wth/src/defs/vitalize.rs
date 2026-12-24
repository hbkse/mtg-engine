use crate::helpers::*;
use crate::ids::VITALIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vitalize: Untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VITALIZE, "Vitalize", "{G}").spell(
        vec![],
        Effect::Untap(Objects::Matching(creatures_you_control())),
    )
}
