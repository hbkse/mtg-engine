use crate::ids::WANDERERS_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wanderer's Intervention: Wanderer's Intervention deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WANDERERS_INTERVENTION, "Wanderer's Intervention", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
