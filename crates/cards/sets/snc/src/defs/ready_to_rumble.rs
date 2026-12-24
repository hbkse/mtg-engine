use crate::ids::READY_TO_RUMBLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ready to Rumble: Choose one —
// • Ready to Rumble deals 5 damage to target creature or planeswalker.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(READY_TO_RUMBLE, "Ready to Rumble", "{4}{R}").modal(vec![
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(5, 0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
