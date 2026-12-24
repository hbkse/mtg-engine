use crate::ids::REVOKE_EXISTENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Revoke Existence: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVOKE_EXISTENCE, "Revoke Existence", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
