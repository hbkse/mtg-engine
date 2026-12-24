use crate::helpers::*;
use crate::ids::HARSH_SUSTENANCE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harsh Sustenance: Harsh Sustenance deals X damage to any target and you gain X life, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    let x = || count(creatures_you_control());
    CardDefinition::instant(HARSH_SUSTENANCE, "Harsh Sustenance", "{1}{W}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: x(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]),
    )
}
