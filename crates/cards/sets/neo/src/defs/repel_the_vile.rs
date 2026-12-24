use crate::ids::REPEL_THE_VILE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repel the Vile: Choose one —
// • Exile target creature with power 4 or greater.
// • Exile target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEL_THE_VILE, "Repel the Vile", "{3}{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::exile(Objects::Target(0)),
        ),
    ])
}
