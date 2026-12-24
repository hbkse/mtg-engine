use crate::ids::JOUST_THROUGH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Joust Through: Joust Through deals 3 damage to target attacking or blocking creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOUST_THROUGH, "Joust Through", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(1)]),
    )
}
