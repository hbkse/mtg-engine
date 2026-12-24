use crate::ids::DESPARK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Despark: Exile target permanent with mana value 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPARK, "Despark", "{W}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().min_mana_value(4),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
