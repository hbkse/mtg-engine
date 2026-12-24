use crate::ids::FRACTURE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fracture: Destroy target artifact, enchantment, or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRACTURE, "Fracture", "{W}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Enchantment,
            CardType::Planeswalker,
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
