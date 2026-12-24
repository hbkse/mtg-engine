use crate::ids::RECLAIMING_VINES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reclaiming Vines: Destroy target artifact, enchantment, or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECLAIMING_VINES, "Reclaiming Vines", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment)
                .with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
