use crate::ids::HEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hex: Destroy six target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEX, "Hex", "{4}{B}{B}").spell(
        vec![TargetSpec::creature().exactly(Amount::Fixed(6))],
        Effect::Destroy(Objects::EachTarget),
    )
}
