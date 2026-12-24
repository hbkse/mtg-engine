use crate::ids::PIERCING_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Piercing Light: Piercing Light deals 2 damage to target attacking or blocking creature. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIERCING_LIGHT, "Piercing Light", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![Effect::damage(2, 0), Effect::scry(1)]),
    )
}
