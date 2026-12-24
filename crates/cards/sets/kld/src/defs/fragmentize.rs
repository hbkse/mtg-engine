use crate::helpers::*;
use crate::ids::FRAGMENTIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fragmentize: Destroy target artifact or enchantment with mana value 4 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRAGMENTIZE, "Fragmentize", "{W}").spell(
        vec![TargetSpec::object(
            artifact_or_enchantment().max_mana_value(4),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
