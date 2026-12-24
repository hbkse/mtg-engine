use crate::helpers::*;
use crate::ids::STEER_CLEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steer Clear: Steer Clear deals 2 damage to target attacking or blocking creature. Steer Clear deals 4 damage to that creature instead if you controlled a Mount as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEER_CLEAR, "Steer Clear", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        // Rule 601.2i: the Mount is judged as the spell is cast.
        Effect::if_else(
            Condition::WhenCast(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Mount").you_control(),
            ))),
            Effect::damage(4, 0),
            Effect::damage(2, 0),
        ),
    )
}
