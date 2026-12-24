use crate::ids::RIGHTEOUS_BLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Righteous Blow: Righteous Blow deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIGHTEOUS_BLOW, "Righteous Blow", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(2, 0),
    )
}
