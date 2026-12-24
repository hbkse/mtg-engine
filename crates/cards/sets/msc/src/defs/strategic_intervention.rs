use crate::helpers::*;
use crate::ids::STRATEGIC_INTERVENTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Strategic Intervention: Whenever a creature you control attacks alone, it gets +1/+1 until end of turn. Tap up to one target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STRATEGIC_INTERVENTION, "Strategic Intervention", "{1}{W}")
        .with_ability(
            // Rule 506.5.
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::seq(vec![
                    Effect::pump(Objects::Triggering, 1, 1),
                    Effect::Tap(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever a creature you control attacks alone, it gets +1/+1 until end of turn. Tap up to one target creature defending player controls."),
        )
}
