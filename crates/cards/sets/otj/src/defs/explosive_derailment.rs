use crate::ids::EXPLOSIVE_DERAILMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Explosive Derailment: Spree (Choose one or more additional costs.)
// + {2} — Explosive Derailment deals 4 damage to target creature.
// + {2} — Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPLOSIVE_DERAILMENT, "Explosive Derailment", "{R}").spree(vec![
        ("{2}", vec![TargetSpec::creature()], Effect::damage(4, 0)),
        (
            "{2}",
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
