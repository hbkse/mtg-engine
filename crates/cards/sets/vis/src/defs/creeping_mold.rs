use crate::ids::CREEPING_MOLD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Creeping Mold: Destroy target artifact, enchantment, or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CREEPING_MOLD, "Creeping Mold", "{2}{G}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Enchantment,
            CardType::Land,
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
