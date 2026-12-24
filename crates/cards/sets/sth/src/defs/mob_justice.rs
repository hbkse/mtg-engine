use crate::helpers::*;
use crate::ids::MOB_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mob Justice: Mob Justice deals damage to target player or planeswalker equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOB_JUSTICE, "Mob Justice", "{1}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(creatures_you_control()),
        },
    )
}
