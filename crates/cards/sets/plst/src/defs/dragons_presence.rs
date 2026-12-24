use crate::ids::DRAGONS_PRESENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dragon's Presence: Dragon's Presence deals 5 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONS_PRESENCE, "Dragon's Presence", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(5, 0),
    )
}
