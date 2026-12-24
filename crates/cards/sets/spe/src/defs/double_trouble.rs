use crate::helpers::*;
use crate::ids::DOUBLE_TROUBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Double Trouble: Double the power of each creature you control until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOUBLE_TROUBLE, "Double Trouble", "{4}{R}").spell(
        vec![],
        // Rule 701.10b: each gets +X/+0, X its own power.
        Effect::double_power(Objects::Matching(creatures_you_control())),
    )
}
