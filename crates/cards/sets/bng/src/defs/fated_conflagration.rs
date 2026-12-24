use crate::ids::FATED_CONFLAGRATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Fated Conflagration: Fated Conflagration deals 5 damage to target creature or planeswalker. If it's your turn, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATED_CONFLAGRATION, "Fated Conflagration", "{1}{R}{R}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::when(Condition::YourTurn, Effect::scry(2)),
        ]),
    )
}
