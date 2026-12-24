use crate::helpers::*;
use crate::ids::WRAP_IN_VIGOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wrap in Vigor: Regenerate each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRAP_IN_VIGOR, "Wrap in Vigor", "{1}{G}").spell(
        vec![],
        Effect::regenerate(Objects::Matching(creatures_you_control())),
    )
}
