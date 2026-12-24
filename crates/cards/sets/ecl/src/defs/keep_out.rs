use crate::ids::KEEP_OUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keep Out: Choose one —
// • Keep Out deals 4 damage to target tapped creature.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KEEP_OUT, "Keep Out", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::damage(4, 0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
