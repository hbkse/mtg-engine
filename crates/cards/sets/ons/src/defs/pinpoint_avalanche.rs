use crate::ids::PINPOINT_AVALANCHE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pinpoint Avalanche: Pinpoint Avalanche deals 4 damage to target creature. The damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PINPOINT_AVALANCHE, "Pinpoint Avalanche", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage_by_cant_be_prevented(Objects::This),
            Effect::damage(4, 0),
        ]),
    )
}
