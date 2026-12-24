use crate::helpers::*;
use crate::ids::FEEDBACK_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Feedback Bolt: Feedback Bolt deals damage to target player or planeswalker equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEEDBACK_BOLT, "Feedback Bolt", "{4}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: artifacts_you_control(),
        },
    )
}
