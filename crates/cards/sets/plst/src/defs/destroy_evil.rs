use crate::ids::DESTROY_EVIL;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Destroy Evil: Choose one —
// • Destroy target creature with toughness 4 or greater.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESTROY_EVIL, "Destroy Evil", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().min_toughness(4),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
