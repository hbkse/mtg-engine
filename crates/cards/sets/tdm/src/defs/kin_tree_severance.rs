use crate::ids::KIN_TREE_SEVERANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kin-Tree Severance: Exile target permanent with mana value 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KIN_TREE_SEVERANCE, "Kin-Tree Severance", "{2/W}{2/B}{2/G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().min_mana_value(3),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
