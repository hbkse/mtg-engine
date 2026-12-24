use crate::ids::DIVINE_ARROW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Divine Arrow: Divine Arrow deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_ARROW, "Divine Arrow", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
