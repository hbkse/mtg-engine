use crate::helpers::*;
use crate::ids::ROCKET_LAUNCHER;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rocket Launcher: {2}: This artifact deals 1 damage to any target. Destroy this artifact at the beginning of the next end step. Activate only if you've controlled this artifact continuously since the beginning of your most recent turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROCKET_LAUNCHER, "Rocket Launcher", "{4}").with_ability(
        // Rule 602.5b: the activation restriction; like summoning sickness
        // (302.6), but for a noncreature artifact.
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().controlled_since_turn_began(true),
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}")],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::damage(1, 0),
                    // Rule 603.7: a delayed trigger destroying the artifact.
                    at_next_end_step(Effect::Destroy(Objects::This)),
                ]),
            )
        })
        .with_text("{2}: This artifact deals 1 damage to any target. Destroy this artifact at the beginning of the next end step. Activate only if you've controlled this artifact continuously since the beginning of your most recent turn."),
    )
}
