use crate::helpers::*;
use crate::ids::TENDRILS_OF_CORRUPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tendrils of Corruption: Tendrils of Corruption deals X damage to target creature and you gain X life, where X is the number of Swamps you control.
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp").you_control());
    CardDefinition::instant(TENDRILS_OF_CORRUPTION, "Tendrils of Corruption", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: swamps(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: swamps(),
            },
        ]),
    )
}
