use crate::ids::HUNT_DOWN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Hunt Down: Target creature blocks target creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNT_DOWN, "Hunt Down", "{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        // Rule 509.1c: a requirement; with nothing legal it does nothing.
        Effect::must_block(Objects::Target(0), Objects::TargetAsChosen(1)),
    )
}
