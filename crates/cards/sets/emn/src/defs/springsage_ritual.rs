use crate::ids::SPRINGSAGE_RITUAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Springsage Ritual: Destroy target artifact or enchantment. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPRINGSAGE_RITUAL, "Springsage Ritual", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
