use crate::ids::SANDS_OF_TIME;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Sands of Time: Each player skips their untap step.
// At the beginning of each player's upkeep, that player simultaneously untaps each tapped artifact, creature, and land they control and taps each untapped artifact, creature, and land they control.
pub fn card() -> CardDefinition {
    let theirs = || {
        ObjectFilter::permanent()
            .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
            .controlled_by(ControllerFilter::ActivePlayer)
    };
    CardDefinition::artifact(SANDS_OF_TIME, "Sands of Time", "{4}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::Any,
            step: Step::Untap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::TapAndUntap {
                    tap: Objects::Matching(theirs().tapped(false)),
                    untap: Objects::Matching(theirs().tapped(true)),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player simultaneously untaps each tapped artifact, creature, and land they control and taps each untapped artifact, creature, and land they control."),
        )
}
