use crate::helpers::*;
use crate::ids::SHOWSTOPPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Showstopper: Until end of turn, creatures you control gain "When this creature dies, it deals 2 damage to target creature an opponent controls."
pub fn card() -> CardDefinition {
    // Rule 611.2c: only the creatures you control as it resolves.
    CardDefinition::instant(SHOWSTOPPER, "Showstopper", "{1}{B}{R}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(creatures_you_control()),
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::damage(2, 0),
            )
            .with_text("When this creature dies, it deals 2 damage to target creature an opponent controls."),
        ),
    )
}
