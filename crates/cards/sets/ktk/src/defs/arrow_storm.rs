use crate::ids::ARROW_STORM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Arrow Storm: Arrow Storm deals 4 damage to any target.
// Raid — If you attacked this turn, instead Arrow Storm deals 5 damage to that permanent or player and the damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARROW_STORM, "Arrow Storm", "{3}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::if_else(
            Condition::you_attacked_this_turn(),
            Effect::seq(vec![
                // Rule 615.12.
                Effect::damage_by_cant_be_prevented(Objects::This),
                Effect::damage(5, 0),
            ]),
            Effect::damage(4, 0),
        ),
    )
}
