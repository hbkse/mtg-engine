use crate::ids::CRUSH_CONTRABAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crush Contraband: Choose one or both —
// • Exile target artifact.
// • Exile target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSH_CONTRABAND, "Crush Contraband", "{3}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::exile(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::exile(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
