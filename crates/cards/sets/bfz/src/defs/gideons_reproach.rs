use crate::ids::GIDEONS_REPROACH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon's Reproach: Gideon's Reproach deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIDEONS_REPROACH, "Gideon's Reproach", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
