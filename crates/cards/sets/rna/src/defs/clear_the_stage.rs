use crate::helpers::*;
use crate::ids::CLEAR_THE_STAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Clear the Stage: Target creature gets -3/-3 until end of turn. If you control a creature with power 4 or greater, you may return up to one target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLEAR_THE_STAGE, "Clear the Stage", "{4}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
        ],
        Effect::seq(vec![
            Effect::pump(0, -3, -3),
            Effect::when(
                control_at_least(creatures_you_control().min_power(4), 1),
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(1))),
                },
            ),
        ]),
    )
}
