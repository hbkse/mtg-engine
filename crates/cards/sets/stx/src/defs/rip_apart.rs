use crate::helpers::*;
use crate::ids::RIP_APART;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rip Apart: Choose one —
// • Rip Apart deals 3 damage to target creature or planeswalker.
// • Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIP_APART, "Rip Apart", "{R}{W}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(3, 0),
        ),
        (
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
