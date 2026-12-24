use crate::ids::FIERY_INTERVENTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fiery Intervention: Choose one —
// • Fiery Intervention deals 5 damage to target creature.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERY_INTERVENTION, "Fiery Intervention", "{4}{R}").modal(vec![
        (vec![TargetSpec::creature()], Effect::damage(5, 0)),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
