use crate::helpers::*;
use crate::ids::THUNDERING_REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thundering Rebuke: Thundering Rebuke deals 4 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THUNDERING_REBUKE, "Thundering Rebuke", "{1}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(4),
        },
    )
}
