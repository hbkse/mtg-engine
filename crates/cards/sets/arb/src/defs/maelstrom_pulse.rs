use crate::helpers::*;
use crate::ids::MAELSTROM_PULSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maelstrom Pulse: Destroy target nonland permanent and all other permanents with the same name as that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAELSTROM_PULSE, "Maelstrom Pulse", "{1}{B}{G}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::Destroy(target_and_namesakes(ObjectFilter::permanent())),
    )
}
