use crate::ids::BEDEVIL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bedevil: Destroy target artifact, creature, or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEDEVIL, "Bedevil", "{B}{B}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Planeswalker,
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
